// Node에서 장면 호스트 묶음을 실행하는 환경. 앱에서 Rust가 맡는 native 함수를 대신한다.
import fs from 'node:fs'
import vm from 'node:vm'
import zlib from 'node:zlib'
import {fileURLToPath} from 'node:url'

export const shared=fileURLToPath(new URL('../../../../public/',import.meta.url))
/** 머리 부분만 읽어 그림 크기를 구한다. */
export function imageSize(b){
  if(b.readUInt32BE(0)===0x89504e47)return [b.readUInt32BE(16),b.readUInt32BE(20)]
  if(b.readUInt16BE(0)===0xffd8)for(let i=2;i<b.length;){
    const kind=b[i+1]
    if(kind>=0xc0&&kind<=0xcf&&![0xc4,0xc8,0xcc].includes(kind))return [b.readUInt16BE(i+7),b.readUInt16BE(i+5)]
    i+=2+b.readUInt16BE(i+2)
  }
  if(b.toString('latin1',8,12)==='WEBP'){
    const kind=b.toString('latin1',12,16)
    if(kind==='VP8X')return [1+b.readUIntLE(24,3),1+b.readUIntLE(27,3)]
    if(kind==='VP8 ')return [b.readUInt16LE(26)&0x3fff,b.readUInt16LE(28)&0x3fff]
    if(kind==='VP8L'){const n=b.readUInt32LE(21);return [1+(n&0x3fff),1+(n>>>14&0x3fff)]}
  }
  const hdr=/-Y (\d+) \+X (\d+)/.exec(b.toString('latin1',0,512))
  if(hdr)return [+hdr[2],+hdr[1]]
  throw Error('그림 크기를 알 수 없음')
}

/** 새 문맥에 묶음을 실행한다. 장면마다 새로 만들면 앞 장면의 캐시가 섞이지 않는다. native로 앱의 다른 함수도 대신할 수 있다. */
export function load(source,filename='scene-host.js',native={}){
  const box={
    native:{size:f=>imageSize(fs.readFileSync(shared+f)),text:b=>Buffer.from(b).toString('utf8'),
      now:()=>performance.now(),log:(level,text)=>level!=='log'&&console.error(level,text),...native},
    performance,setTimeout,clearTimeout,setInterval,clearInterval,queueMicrotask
  }
  const context=vm.createContext(box)
  box.evaluate=text=>vm.runInContext(text,context)
  // 장면 코드가 배열의 형식을 확인하므로 버퍼는 이 문맥에서 만들어야 한다.
  const make=box.evaluate('(n=>new ArrayBuffer(n))'),view=box.evaluate('(b=>new Uint8Array(b))')
  const own=call=>(...a)=>{const b=call(...a);if(!b)return null;const c=make(b.byteLength);view(c).set(b);return c}
  box.native.read=own(f=>{try{return fs.readFileSync(shared+f)}catch{return null}})
  box.native.gunzip=own(b=>zlib.gunzipSync(Buffer.from(b)))
  box.native.utf8=own(s=>Buffer.from(s))
  vm.runInContext(source,context,{filename})
  return box
}
