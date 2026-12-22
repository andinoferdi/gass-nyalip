import type {Metadata,Viewport} from 'next'
import '@fontsource/barlow-condensed/latin-900.css'
import '@fontsource/barlow/latin-600.css'
import '@fontsource/barlow/latin-800.css'
import '@fontsource/barlow/latin-900.css'
import './game.css'
export const metadata:Metadata={title:'Gass Nyalip — Jalur Senja',description:'Turun dari kebun teh ke pesisir. Pilih mobilmu dan salip Bayu sebelum finis.'}
export const viewport:Viewport={width:'device-width',initialScale:1,viewportFit:'cover',themeColor:'#161715'}
export default function Layout({children}:{children:React.ReactNode}){
  return <html lang="id"><body>{children}</body></html>
}
