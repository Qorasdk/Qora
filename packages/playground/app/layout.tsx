import type {Metadata} from 'next';
import './style.css';
export const metadata:Metadata={title:'Qora Playground · Experimental 0.1.0',description:'Explore Qora: a compiled language for Solana, with checked arithmetic and explicit source contracts.'};
export default function Layout({children}:{children:React.ReactNode}){return <html lang="en"><body>{children}</body></html>;}
