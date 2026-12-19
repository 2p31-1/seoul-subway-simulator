// 지형과 강물의 화면 비교용 바탕 장면. 웹 장면 묶음과 함께, 지형과 강의 update가 받은 값과 웹 물체의 번호를 적는다.
//   PORT_MATH_WASM=<seoul_math.wasm> node scripts/port/land-base.mjs <포즈,포즈> <폴더>
// 폴더에 <포즈>.scn과 <포즈>.land가 생긴다. cargo run -p seoul-render --features oracle --example land-swap 이 읽는다.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {loadPoses,selectPoses} from '../parity/poses.mjs'
import {bundle} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'
import {encode} from './encode.mjs'
import {useChromeMath} from './chrome-math.mjs'
useChromeMath()
const [term,out]=process.argv.slice(2)
if(!out){console.error('land-base.mjs <포즈> <폴더>');process.exit(2)}
const root=fileURLToPath(new URL('../../',import.meta.url)),code=path.join(root,'.cache','land-host-'+process.pid+'.js')
fs.mkdirSync(path.dirname(code),{recursive:true});fs.mkdirSync(out,{recursive:true})
await bundle(code)
const source=fs.readFileSync(code,'utf8')
fs.unlinkSync(code)
// Node의 캔버스 대역은 화소를 읽지 못해, 읽어서 잡티를 더하는 보도블록이 검게 된다. 네모만 채운 그림은 여기서 계산한다.
const readable=()=>{
  const type=Object.getPrototypeOf(document.createElement('canvas').getContext('2d')),fill=type.fillRect,drawn=new WeakMap()
  type.fillRect=function(...q){
    if(!drawn.has(this))drawn.set(this,[])
    drawn.get(this).push([this.fillStyle,...q])
    return fill.apply(this,q)
  }
  type.getImageData=function(x,y,w,h){
    const data=new Uint8ClampedArray(w*h*4)
    for(const [style,a,b,c,d] of drawn.get(this)??[]){
      const hex=/^#([0-9a-f]{6})([0-9a-f]{2})?$/i.exec(style)
      if(!hex)throw Error('읽을 수 없는 채우기 '+style)
      const rgb=[0,2,4].map(i=>parseInt(hex[1].slice(i,i+2),16)),o=hex[2]?parseInt(hex[2],16)/255:1
      for(let v=Math.max(y,b);v<Math.min(y+h,b+d);v++)for(let u=Math.max(x,a);u<Math.min(x+w,a+c);u++){
        const k=((v-y)*w+u-x)*4
        for(let i=0;i<3;i++)data[k+i]+=(rgb[i]-data[k+i])*o
        data[k+3]+=(255-data[k+3])*o
      }
    }
    return {width:w,height:h,data}
  }
}
const run=async p=>{
  await host.open(p)
  if(host.error)throw Error(host.error)
  const w=host.world,c=w.course,land=w.city?.land,rivers=w.rivers
  if(!land)throw Error('지형이 없는 포즈')
  const asked={},keep=(o,name,key)=>{const own=o[name].bind(o);o[name]=(...q)=>{asked[key]=q;return own(...q)}}
  keep(land,'update','land');keep(rivers,'update','rivers')
  let now=performance.now()
  for(let i=0,quiet=0;i<400&&quiet<5;i++){await new Promise(r=>setTimeout(r,30));host.render(now+=250);quiet=host.pending()?0:quiet+1}
  const [x,z,active,time,mode,extent,distance]=asked.land
  const groups={
    terrain:[...land.skin.values()],
    streets:[...land.streets.values(),...land.bunds.values()].map(b=>b.group),
    roads:[...land.decks.values()].flatMap(t=>[t.street.group,t.pavement.group]),
    spans:[land.spans?.group],
    far:[...land.far.tiles.values()],
    corridor:Object.values(land.corridor).map(l=>l?.mesh),
    power:[...land.power.tiles.values()].map(b=>b.group),
    water:[...rivers.meshes,...rivers.channels],
  }
  const objects={},seen={}
  for(const name in groups){
    const list=objects[name]=[]
    let shown=0
    for(const o of groups[name]){
      if(!o?.parent)continue
      o.traverse(m=>list.push(m.id))
      o.traverseVisible(m=>{shown+=!!m.isMesh})
    }
    seen[name]=shown
  }
  return {buffer:host.resync(now+=250),errors:host.errors,seen,port:JSON.stringify({line:c.line,dir:c.dir,track:{...c.track,service:undefined},
    x,z,active,time,mode,extent:extent??null,distance:distance??null,prefs:p.weather??'clear',river:asked.rivers,objects})}
}
for(const p of selectPoses(await loadPoses(),term.split(','))){
  // 장면 코드를 실행하기 전에 Math를 Chrome의 값으로 바꾼다.
  const context=load(''),math=context.evaluate('Math')
  for(const name of Object.getOwnPropertyNames(Math))if(typeof Math[name]==='function')math[name]=Math[name]
  context.evaluate(source)
  context.input=JSON.stringify(p)
  context.evaluate('('+readable+')()')
  const {buffer,port,errors,seen}=await context.evaluate('('+run+')(JSON.parse(input))')
  if(errors.length)console.error(errors.join('\n'))
  fs.writeFileSync(path.join(out,p.id+'.scn'),Buffer.from(buffer))
  fs.writeFileSync(path.join(out,p.id+'.land'),encode(JSON.parse(port)))
  console.log(p.id,(buffer.byteLength/1e6).toFixed(1)+' MB |',Object.entries(seen).map(([k,n])=>k+' '+n).join(', '))
}
