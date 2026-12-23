export interface Position { line: number; character: number }
export interface Range { start: Position; end: Position }
export interface SymbolInfo { name: string; kind: string; detail: string; documentation: string; range: Range; offset: number; scopeStart: number; scopeEnd: number }
export interface Analysis {
  ok: boolean;
  compilerVersion: string;
  diagnostics: { code: string; message: string; file?: string; range: Range; severity: string }[];
  symbols: SymbolInfo[];
  formatted?: string;
  rust?: string;
  idl?: unknown;
  transactionEstimates?: { instruction: string; legacyBytes: number; v0BytesWithoutLookupTables: number; signatures: number; signatureBytes: number; assumptions: string }[];
  sourceTests?: { scope: string; results: { function: string; status: string; checked: number; discarded: number; detail: string }[] };
}
export const keywords = ['program','account','instruction','function','event','error','const','struct','enum','require','requires','ensures','invariant','assert','if','else','return','for','in','import','let','mut','emit','true','false'];
export const types = ['u8','u16','u32','u64','u128','i8','i16','i32','i64','i128','bool','Address','Bytes','Array','Option','Signer','Account','Mut','Init','PDA','SystemProgram','Program','Recipient'];
export const documentation: Record<string,string> = {
  requires: 'Entry precondition. Boolean clauses run in source order and remain executable in release builds.',
  ensures: 'Postcondition on every normal return. result denotes the captured return value. Source proofs cover a bounded pure subset.',
  invariant: 'Checked before a bounded loop and after every completed iteration, including loop exit.',
  assert: 'Executable boolean assertion. A false assertion returns custom program error 5.',
  Signer: 'Native Solana signer capability. It does not identify the transaction signature algorithm.',
  Account: 'Program-owned typed account with discriminator, size, ownership and rent checks.',
  Mut: 'Writable capability. The compiler emits runtime writable-account validation.',
  PDA: 'Program-derived account with canonical seed/bump validation.',
  Init: 'Rent-exempt account initialization through the System Program.',
  function: 'A typed helper function. Checked arithmetic is the default.',
  instruction: 'A Solana instruction entry with validated account capabilities and fixed-width argument encoding.',
  require: 'require(condition, Error::Variant); rejects the instruction when condition is false.',
  MAX_U64: 'Maximum u64 value: 18446744073709551615.',
};
export function findSymbol(analysis: Analysis, name: string, byteOffset: number): SymbolInfo | undefined {
  return analysis.symbols.filter(s => s.name === name && s.scopeStart <= byteOffset && byteOffset <= s.scopeEnd
    && (!['variable','parameter'].includes(s.kind) || s.offset <= byteOffset))
    .sort((a,b) => (a.scopeEnd-a.scopeStart)-(b.scopeEnd-b.scopeStart))[0];
}
export function byteOffset(source: string, utf16Offset: number): number { return new TextEncoder().encode(source.slice(0,utf16Offset)).length; }
