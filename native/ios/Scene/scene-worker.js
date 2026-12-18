// 숨은 WKWebView의 작업자 스레드에서 장면 호스트(scene-host.js)를 돌린다.
// macOS에서 Rust가 맡는 native 함수를 앱의 seoul:// 응답으로 대신하고, 묶음은 POST 본문으로 보낸다.
// 포즈 하나는 scene-host.js(open, frame), 운행 전체는 scene-app.js(start, tick)가 맡는다.
// 작업자에는 문서가 없으므로 캔버스는 명령만 기록한다. 화소는 앱이 macOS와 같은 코드로 그린다.
'use strict'
// 답에는 장면 번호를 붙인다. 앱은 이미 닫은 장면의 늦은 답을 버린다.
let scene=0
// 장면과 운행 묶음이 바꾸기 전의 전역을 잡아 둔다.
const base='seoul://app/',send=fetch.bind(globalThis),now=performance.now.bind(performance),decoder=new TextDecoder,encoder=new TextEncoder
const post=(name,body)=>send(base+name+'/'+scene,{method:'POST',body})
const fail=e=>post('error',e?.stack?String(e)+'\n'+e.stack:String(e))
const get=name=>{
  const x=new XMLHttpRequest
  x.open('GET',base+name,false);x.responseType='arraybuffer';x.send()
  return x.status===200?x.response:null
}
// 압축 해제는 동기 함수여야 한다. 원본 이름을 기억했다가 푼 결과를 앱에서 받는다.
const names=new WeakMap
const pen=new OffscreenCanvas(1,1).getContext('2d')

// 기록한 명령을 실제 캔버스에 실행한다. 장면이 화소를 되읽는 무늬 몇 개에만 쓴다.
function replay(canvas){
  const c=new OffscreenCanvas(canvas.width,canvas.height).getContext('2d'),kept=new Map
  const real=v=>{
    if(v===null||typeof v!=='object')return v
    if(v.gradient!==undefined)return kept.get(v.gradient)
    if(v.path!==undefined)return kept.get(v.path)
    if(v.pattern!==undefined)return kept.get(v.pattern)
    if(v.pixels)return new ImageData(new Uint8ClampedArray(v.pixels.data),v.pixels.width,v.pixels.height)
    if(v.getContext)return replay(v).canvas
    return v
  }
  const line=ops=>{
    const p=new Path2D
    for(const [name,...a] of ops)if(name!=='svg')p[name](...a)
    return p
  }
  const build={'#gradient':(id,kind,...a)=>kept.set(id,c['create'+kind[0].toUpperCase()+kind.slice(1)+'Gradient'](...a)),
    '#stop':(id,at,color)=>kept.get(id).addColorStop(at,color),'#path':(id,ops)=>kept.set(id,line(ops)),
    '#pattern':(id,source,repeat)=>kept.set(id,c.createPattern(real(source),repeat))}
  for(const [name,...a] of canvas.recorder?.ops??[]){
    if(build[name])build[name](...a)
    else if(name[0]==='=')c[name.slice(1)]=real(a[0])
    else if(name!=='#matrix')c[name](...a.map(real))
  }
  return c
}

globalThis.native={
  query:'',
  load:()=>decoder.decode(get('settings')??new ArrayBuffer(0)),
  save:text=>post('settings',text),
  read(name){const b=get(name);if(b)names.set(b,name);return b},
  gunzip:b=>get('gunzip/'+names.get(b)),
  text:b=>decoder.decode(b),
  utf8:s=>encoder.encode(s).buffer,
  size(name){const b=get('size/'+name);return b&&JSON.parse(decoder.decode(b))},
  now,
  log(level,text){if(level==='error'||level==='warn')post('log',text)},
  canvas:{
    measure(font,text){pen.font=font;return pen.measureText(text)},
    read:(canvas,x,y,w,h)=>replay(canvas).getImageData(x,y,w,h).data
  }
}

// 두 묶음은 같은 전역을 쓰므로 한 작업자에서 하나만 읽는다.
let script
function use(name){
  if(!script)importScripts(base+(script=name))
  else if(script!==name)throw Error(script+'를 실행 중인 작업자에서 '+name+'를 쓸 수 없음')
}
async function open([pose,id]){
  scene=id
  use('scene-host.js')
  let shown=''
  const show=setInterval(()=>{if(host.message!==shown)post('progress',shown=host.message)},100)
  await host.open(pose)
  clearInterval(show)
  if(host.error)throw host.error
  await post('ready','')
}
// 웹의 시작 화면부터 실행한다. query는 웹 주소의 ? 뒤와 같다.
let clock=0
function start([query,id]){
  scene=id
  native.query=query
  use('scene-app.js')
  post('ready','')
}
// 화면 시계를 dt초 진행한다. wall은 1970년 기준 ms다. 소리 명령의 표본 배열은 아직 보내지 않는다.
async function tick([dt,wall]){
  clock+=dt*1000
  game.tick(clock,wall)
  // 파일이 동기로 답해도 약속은 작업이 끝나야 이어진다.
  await new Promise(done=>{channel.port1.onmessage=done;channel.port2.postMessage(0)})
  const sounds=game.drain().map(({channels,...message})=>message)
  post('state',`{"state":${game.state()},"sounds":${JSON.stringify(sounds)}}`)
  return post('packet',game.current&&host.ready?host.take():'')
}
const channel=new MessageChannel
const run={open,start,tick,frame:dt=>post('packet',host.frame(dt)),script:source=>{(0,eval)(source)}}
let last=(async()=>{
  // 글자 폭을 재기 전에 글꼴이 있어야 한다.
  const fonts=JSON.parse(decoder.decode(get('fonts')??encoder.encode('[]')))
  await Promise.allSettled(fonts.map(([family,file,options])=>{
    const face=new FontFace(family,`url(${base+file})`,options)
    self.fonts?.add(face)
    return face.load()
  }))
  await post('loaded','')
})().catch(fail)
onmessage=({data:[name,value]})=>{last=last.then(()=>run[name](value)).catch(fail)}
