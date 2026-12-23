/** Qora ABI: fixed-width, little-endian values. No network or wallet access. */
export interface Field { name: string; type: string; executable?: boolean; offset?: number; size?: number; isAccount?: boolean; isSigner?: boolean; isWritable?: boolean; constraints?: Record<string, unknown> }
export interface RecordType { name: string; kind: "account" | "struct" | "event"; tag: number | string; size: number; space?: number; discriminator?: number[]; fields: Field[] }
export interface EnumType { name: string; error: boolean; errorBase: number; variants: string[] }
export interface Instruction { name: string; opcode: number; discriminator?: number[]; params: Field[] }
export interface Abi { version: 1 | 2; program: string; compiler?: string; encoding?: unknown; constants?: {name:string;type:string;value:unknown}[]; runtimeErrors?: unknown; records: RecordType[]; enums: EnumType[]; instructions: Instruction[] }
export interface AccountMeta { address: Uint8Array; isSigner: boolean; isWritable: boolean }
type Type = { name: string; args: string[] };

function parse(type: string): Type {
  const open = type.indexOf("<");
  if (open === -1) return { name: type, args: [] };
  if (!type.endsWith(">")) throw new Error(`Malformed type ${type}`);
  const inner = type.slice(open + 1, -1);
  const args: string[] = [];
  let depth = 0, start = 0;
  for (let i = 0; i < inner.length; i++) {
    if (inner[i] === "<") depth++;
    if (inner[i] === ">") depth--;
    if (inner[i] === "," && depth === 0) { args.push(inner.slice(start, i)); start = i + 1; }
    if (depth < 0) throw new Error(`Malformed type ${type}`);
  }
  if (depth !== 0) throw new Error(`Malformed type ${type}`);
  args.push(inner.slice(start));
  return { name: type.slice(0, open), args };
}
function argument(t: Type, index = 0): string {
  const arg = t.args[index];
  if (arg === undefined) throw new Error(`Missing type argument for ${t.name}`);
  return arg;
}
function length(value: string): number {
  if (!/^\d+$/.test(value)) throw new Error("Invalid array length");
  const n = Number(value);
  if (!Number.isSafeInteger(n) || n > 4096) throw new Error("Array exceeds 4096 elements");
  return n;
}
function checkAbi(abi: Abi): void { if (abi.version !== 1 && abi.version !== 2) throw new Error("Unsupported Qora ABI version"); }
function object(value: unknown): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) throw new Error("Expected record object");
  return value as Record<string, unknown>;
}
function exactKeys(value: Record<string, unknown>, fields: Field[]): void {
  if (Object.keys(value).length !== fields.length || fields.some(f => !Object.hasOwn(value, f.name))) throw new Error("Record fields do not match ABI");
}
function integer(value: unknown): bigint {
  if (typeof value === "bigint") return value;
  if (typeof value === "number" && Number.isSafeInteger(value)) return BigInt(value);
  throw new Error("Expected bigint or safe integer");
}
function encode(abi: Abi, type: string, value: unknown, depth: number): number[] {
  if (depth > 64) throw new Error("Type nesting exceeds 64");
  const int = /^([ui])(8|16|32|64|128)$/.exec(type);
  if (int) {
    const bits = BigInt(int[2]!); const signed = int[1] === "i";
    let n = integer(value);
    const min = signed ? -(1n << (bits - 1n)) : 0n;
    const max = (1n << (signed ? bits - 1n : bits)) - 1n;
    if (n < min || n > max) throw new Error(`Integer outside ${type}`);
    if (n < 0) n += 1n << bits;
    const out: number[] = [];
    for (let i = 0; i < Number(bits) / 8; i++) { out.push(Number(n & 255n)); n >>= 8n; }
    return out;
  }
  if (type === "bool") { if (typeof value !== "boolean") throw new Error("Expected bool"); return [Number(value)]; }
  if (type === "Address") {
    if (!(value instanceof Uint8Array) || value.length !== 32) throw new Error("Address requires 32 bytes");
    return [...value];
  }
  const t = parse(type);
  if (t.name === "Bytes" || t.name === "Array") {
    const elem = t.name === "Bytes" ? "u8" : argument(t);
    const size = length(argument(t, t.name === "Bytes" ? 0 : 1));
    if ((!Array.isArray(value) && !(value instanceof Uint8Array)) || value.length !== size) throw new Error("Array length mismatch");
    return Array.from(value as ArrayLike<unknown>).flatMap(v => encode(abi, elem, v, depth + 1));
  }
  if (t.name === "Option") {
    const elem = argument(t);
    if (value === null) return [0, ...new Array<number>(sizeOf(abi, elem, depth + 1)).fill(0)];
    const option = object(value);
    if (Object.keys(option).length !== 1 || !Object.hasOwn(option, "some")) throw new Error("Option requires null or { some: value }");
    return [1, ...encode(abi, elem, option.some, depth + 1)];
  }
  const record = abi.records.find(r => r.name === type);
  if (record) {
    const fields = object(value); exactKeys(fields, record.fields);
    return record.fields.flatMap(f => encode(abi, f.type, fields[f.name], depth + 1));
  }
  const enumeration = abi.enums.find(e => e.name === type);
  if (enumeration && typeof value === "string") {
    const index = enumeration.variants.indexOf(value);
    if (index >= 0 && index < 256) return [index];
  }
  throw new Error(`Unsupported type or value: ${type}`);
}
function sizeOf(abi: Abi, type: string, depth = 0): number {
  if (depth > 64) throw new Error("Type nesting exceeds 64");
  const int = /^[ui](8|16|32|64|128)$/.exec(type);
  if (int) return Number(int[1]) / 8;
  if (type === "bool") return 1;
  if (type === "Address") return 32;
  const t = parse(type);
  if (t.name === "Bytes") return length(argument(t));
  if (t.name === "Array") return length(argument(t, 1)) * sizeOf(abi, argument(t), depth + 1);
  if (t.name === "Option") return 1 + sizeOf(abi, argument(t), depth + 1);
  const r = abi.records.find(r => r.name === type);
  if (r) return r.fields.reduce((n, f) => n + sizeOf(abi, f.type, depth + 1), 0);
  if (abi.enums.some(e => e.name === type)) return 1;
  throw new Error(`Unknown type ${type}`);
}
class Reader {
  offset = 0;
  constructor(readonly bytes: Uint8Array) {}
  take(n: number): Uint8Array {
    if (this.offset + n > this.bytes.length) throw new Error("Truncated data");
    const result = this.bytes.slice(this.offset, this.offset + n); this.offset += n; return result;
  }
}
function decode(abi: Abi, type: string, reader: Reader, depth: number): unknown {
  if (depth > 64) throw new Error("Type nesting exceeds 64");
  const int = /^([ui])(8|16|32|64|128)$/.exec(type);
  if (int) {
    const bits = Number(int[2]); const bytes = reader.take(bits / 8); let value = 0n;
    for (let i = bytes.length - 1; i >= 0; i--) value = (value << 8n) | BigInt(bytes[i]!);
    if (int[1] === "i" && value >= (1n << BigInt(bits - 1))) value -= 1n << BigInt(bits);
    return value;
  }
  if (type === "bool") { const b = reader.take(1)[0]!; if (b > 1) throw new Error("Noncanonical bool"); return b === 1; }
  if (type === "Address") return reader.take(32);
  const t = parse(type);
  if (t.name === "Bytes") return reader.take(length(argument(t)));
  if (t.name === "Array") return Array.from({ length: length(argument(t, 1)) }, () => decode(abi, argument(t), reader, depth + 1));
  if (t.name === "Option") {
    const tag = reader.take(1)[0];
    if (tag === 0) { if (reader.take(sizeOf(abi, argument(t))).some(b => b !== 0)) throw new Error("Noncanonical None"); return null; }
    if (tag === 1) return { some: decode(abi, argument(t), reader, depth + 1) };
    throw new Error("Invalid Option tag");
  }
  const record = abi.records.find(r => r.name === type);
  if (record) return Object.fromEntries(record.fields.map(f => [f.name, decode(abi, f.type, reader, depth + 1)]));
  const enumeration = abi.enums.find(e => e.name === type);
  if (enumeration) { const variant = enumeration.variants[reader.take(1)[0]!]; if (variant === undefined) throw new Error("Invalid enum tag"); return variant; }
  throw new Error(`Unknown type ${type}`);
}
function checkSize(abi: Abi, type: string): void {
  if (sizeOf(abi, type) > 4096) throw new Error("Data type exceeds 4096 bytes");
}
export function encodeValue(abi: Abi, type: string, value: unknown): Uint8Array { checkAbi(abi); checkSize(abi, type); return Uint8Array.from(encode(abi, type, value, 0)); }
export function decodeValue(abi: Abi, type: string, bytes: Uint8Array): unknown {
  checkAbi(abi); checkSize(abi, type); const reader = new Reader(bytes); const value = decode(abi, type, reader, 0);
  if (reader.offset !== bytes.length) throw new Error("Trailing data"); return value;
}
export function decodeAccount(abi: Abi, name: string, bytes: Uint8Array): unknown {
  checkAbi(abi); const record = abi.records.find(r => r.name === name && r.kind === "account");
  if (!record) throw new Error(`Unknown account ${name}`);
  const reader = new Reader(bytes);
  if (decode(abi, "u64", reader, 0) !== BigInt(record.tag)) throw new Error("Account discriminator mismatch");
  return decodeValue(abi, name, bytes.slice(reader.offset));
}
export function buildInstruction(abi: Abi, name: string, values: Record<string, unknown>, accounts: Record<string, Uint8Array>): { data: Uint8Array; accounts: AccountMeta[] } {
  checkAbi(abi); const ix = abi.instructions.find(i => i.name === name);
  if (!ix) throw new Error(`Unknown instruction ${name}`);
  const metas: AccountMeta[] = []; const chunks: number[] = encode(abi, "u32", ix.opcode, 0);
  const dataFields: Field[] = [], accountFields: Field[] = [];
  for (const p of ix.params) {
    const t = parse(p.type);
    if (p.isAccount || ["Signer", "Account", "Mut", "Init", "PDA", "SystemProgram", "Program", "Recipient"].includes(t.name)) {
      accountFields.push(p);
      const address = accounts[p.name];
      if (!(address instanceof Uint8Array) || address.length !== 32) throw new Error(`Missing 32-byte account ${p.name}`);
      if (metas.some(m => m.address.every((b, i) => b === address[i]))) throw new Error("Duplicate account address");
      const isSigner = p.isSigner ?? (t.name === "Signer" || (t.name === "Mut" && argument(t) === "Signer") || (t.name === "Init" && parse(argument(t)).name !== "PDA"));
      metas.push({ address: address.slice(), isSigner, isWritable: p.isWritable ?? (t.name === "Mut" || t.name === "Init") });
    } else { checkSize(abi, p.type); dataFields.push(p); chunks.push(...encode(abi, p.type, values[p.name], 0)); }
  }
  exactKeys(values, dataFields); exactKeys(accounts, accountFields);
  return { data: Uint8Array.from(chunks), accounts: metas };
}
