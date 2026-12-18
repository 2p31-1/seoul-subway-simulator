// 웹의 캔버스 그리기 함수를 Node에서 실행하고 명령을 JSON으로 출력한다.
//   node scripts/port/canvas.mjs <모듈>      scripts/port/canvas/<모듈>.mjs 의 그림 목록
// 결과: {drawings:[{name,input,width,height,opaque,ops,canvases:[{width,height,opaque,ops}]}],values}
// 글자 폭은 canvas.js의 추정식, 화소 읽기는 0이다. Rust의 seoul-canvas `trace`가 같은 규칙을 쓴다.
import fs from 'node:fs'
import {makeCanvas,pathClass} from '../../native/metal/js/host/canvas.js'

const made=[]
const create=()=>{const c=makeCanvas();made.push(c);return c}
globalThis.Path2D=pathClass()
globalThis.document={documentElement:{lang:'ko'},createElement:name=>{
  if(name!=='canvas')throw Error('지원하지 않는 요소 '+name)
  return create()
}}

// fixture.mjs가 노선 자료를 읽는 길. 파일은 public/에 있다.
globalThis.fetch=async url=>{
  const bytes=fs.readFileSync(new URL('../../public/'+url.replace(/^\.\//,''),import.meta.url))
  return {ok:true,json:async()=>JSON.parse(bytes),arrayBuffer:async()=>bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength)}
}

const drawings=[],values={}
function record(name,canvas,input){
  const canvases=[],ids=new Map()
  const encode=v=>{
    if(v===null||typeof v!=='object')return Object.is(v,undefined)?null:v
    if(Array.isArray(v))return v.map(encode)
    if(v.pixels)return {pixels:{width:v.pixels.width,height:v.pixels.height,data:Array.from(v.pixels.data)}}
    if(v.getContext){
      if(!ids.has(v)){
        const entry={};ids.set(v,canvases.push(entry)-1);Object.assign(entry,body(v))
      }
      return {canvas:ids.get(v)}
    }
    if(ArrayBuffer.isView(v))return [...v]
    return v
  }
  const body=c=>({width:c.width,height:c.height,opaque:c.recorder?.options?.alpha===false,ops:(c.recorder?.log??[]).map(encode)})
  drawings.push({name,input,...body(canvas),canvases})
}
/** 한 장을 그린다. paint(ctx,w,h). input은 Rust에서 같은 그림을 그릴 때 읽는 값이다. */
export function draw(name,width,height,paint,input){
  const c=create();c.width=width;c.height=height
  paint(c.getContext('2d'),width,height)
  record(name,c,input)
}
/** 여러 그림이 함께 쓰는 값. */
export const give=(name,value)=>{values[name]=value}
/** 실행하는 동안 만들어진 캔버스를 순서대로 기록한다. 이름은 name.0, name.1, … */
export function capture(name,run){
  const from=made.length,value=run()
  made.slice(from).forEach((c,i)=>record(name+'.'+i,c))
  return value
}
if(process.argv[1]===new URL(import.meta.url).pathname){
  const {default:run}=await import('./canvas/'+process.argv[2]+'.mjs')
  await run({draw,capture,give})
  process.stdout.write(JSON.stringify({drawings,values}))
}
