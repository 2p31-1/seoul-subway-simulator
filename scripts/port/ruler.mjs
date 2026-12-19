// 앱과 같은 CoreText 글자 폭. PORT_RULER에 cargo의 예제 ruler 실행 파일을 주면 켜진다.
//   cargo build --release -p seoul-port --example ruler
// 없으면 measure가 undefined라 canvas.js의 추정식을 쓴다. 추정식은 폭으로 글자 크기를 고르는 표지에서 실제와 달라진다.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {execFileSync,spawn} from 'node:child_process'
function start(program){
  // measureText는 바로 답해야 하므로 이름 있는 파이프를 동기로 읽고 쓴다.
  const dir=fs.mkdtempSync(path.join(os.tmpdir(),'ruler-')),ask=path.join(dir,'ask'),answer=path.join(dir,'answer')
  execFileSync('mkfifo',[ask,answer])
  spawn('/bin/sh',['-c','exec "$0" <"$1" >"$2"',program,ask,answer],{stdio:['ignore','ignore','inherit']}).unref()
  const to=fs.openSync(ask,'w'),from=fs.openSync(answer,'r'),known=new Map(),chunk=Buffer.alloc(65536)
  fs.rmSync(dir,{recursive:true})
  return (...request)=>{
    const key=JSON.stringify(request)
    if(!known.has(key)){
      fs.writeSync(to,key+'\n')
      let line=''
      while(!line.endsWith('\n')){
        const n=fs.readSync(from,chunk)
        if(!n)throw Error('글자 폭을 재는 프로그램이 멈춤')
        line+=chunk.toString('latin1',0,n)
      }
      known.set(key,JSON.parse(line))
    }
    return known.get(key)
  }
}
export const measure=process.env.PORT_RULER?start(process.env.PORT_RULER):undefined
