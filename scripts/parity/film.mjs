// 후처리(src/scene/post.ts의 Film)만 Chrome에서 실행한다. 만든 색·깊이 그림을 넣고 나온 화면을 파일로 남긴다.
//   node scripts/parity/film.mjs <폴더>
//   FILM_CASES=<폴더> cargo test --release -p seoul-render --lib -- --ignored --nocapture film   # native/metal에서
// 폴더에 사례마다 <이름>.json(설정), .half(RGBA16F), .depth(f32), .rgba(Chrome의 결과)가 생긴다. 줄은 아래에서 위로 놓인다.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {rolldown} from 'rolldown'
import {openBrowser} from './web.mjs'

const folder=process.argv[2]
if(!folder){console.error('film.mjs <폴더>');process.exit(2)}
fs.mkdirSync(folder,{recursive:true})
const root=fileURLToPath(new URL('../../',import.meta.url))

/** 하늘, 땅, 벽, 가는 기둥과 전선, 밝은 등을 둔 그림. 거리(m)와 선형 색을 화소마다 정한다. */
function picture(w,h,{near,far,night}){
  const half=new Uint16Array(w*h*4),depth=new Float32Array(w*h)
  let seed=7
  const random=()=>(seed=seed*16807%2147483647)/2147483647
  const lamps=Array.from({length:14},()=>({x:random()*w,y:h*(.45+random()*.5),r:1+random()*9,v:2+random()*38,c:[1,.5+random()*.5,.2+random()*.8]}))
  for(let y=0;y<h;y++)for(let x=0;x<w;x++){
    const u=x/w,v=y/h,k=y*w+x
    let z=Infinity,c=night?[.004+v*.01,.006+v*.012,.014+v*.03]:[.32+v*.2,.5+v*.35,.9+v*.6]
    if(v<.47){
      z=1.6/(.47-v+.0004)
      const t=((Math.floor(u*40)+Math.floor(Math.log2(z)*6))&1)*.05
      c=[.12+t,.11+t,.09+t]
    }
    const wall=u<.3?4+u*60:Infinity
    if(wall<z&&v<.8){z=wall;c=[.4*u+.02,.09,.07]}
    // 기둥은 1~4화소, 전선은 1화소다.
    for(const [p,r,d] of [[.36,1,9],[.44,.5,14],[.61,2,6],[.72,.5,31],[.9,1.5,48]])
      if(Math.abs(x-p*w)<r+.01&&d<z&&v>.2){z=d;c=[.02,.022,.02]}
    if(Math.abs(y-(h*.82+18*Math.sin(u*9)))<.5&&z>11){z=11;c=[.01,.01,.01]}
    for(const l of lamps)if(Math.hypot(x-l.x,y-l.y)<l.r){z=Math.min(z,25);c=l.c.map(a=>a*l.v)}
    const s=night&&z<Infinity?.08:1,o=k*4
    for(let i=0;i<3;i++)half[o+i]=toHalf(c[i]*(c[i]>1?1:s))
    half[o+3]=0x3c00
    depth[k]=z===Infinity?1:Math.min(1,far*(z-near)/(z*(far-near)))
  }
  return {half,depth}
}
function toHalf(v){
  if(v<=0)return 0
  const e=Math.max(-14,Math.min(15,Math.floor(Math.log2(v)))),m=Math.round(v/2**e*1024)
  return e===-14&&m<1024?m:((e+15)<<10)+m-1024
}
const cases={
  day:{size:[1440,810],high:true,exposure:.57,daylight:1,near:.035,far:13000},
  night:{size:[1440,810],high:true,exposure:1.01,daylight:0,near:.035,far:13000,night:true},
  station:{size:[1440,810],high:true,exposure:.77,daylight:.37,near:.035,far:13000},
  aerial:{size:[1440,810],high:true,exposure:.81,daylight:1,near:4.2,far:13000},
  low:{size:[1440,810],high:false,exposure:.57,daylight:1,near:.035,far:13000},
  odd:{size:[997,611],high:true,exposure:.57,daylight:.8,near:.035,far:13000}
}

const build=await rolldown({input:'film-page',platform:'browser',logLevel:'warn',plugins:[{
  name:'page',
  resolveId(id){if(id==='film-page')return path.join(root,'scripts/parity/film-page.js')},
  load(id){if(id.endsWith('film-page.js'))return `export * as T from 'three';export {Film} from '../../src/scene/post.ts'`}
}]})
const {output:[{code}]}=await build.generate({format:'iife',name:'Page'})
await build.close()

const browser=await openBrowser()
try{
  const page=await browser.newPage()
  page.on('console',m=>{if(['error','warning'].includes(m.type()))console.error(m.text())})
  await page.setContent('<canvas></canvas>')
  await page.addScriptTag({content:code})
  for(const [name,set] of Object.entries(cases)){
    const {half,depth}=picture(...set.size,set),bytes=a=>Buffer.from(a.buffer)
    const out=await page.evaluate(develop,{...set,half:bytes(half).toString('base64'),depth:bytes(depth).toString('base64')})
    const file=path.join(folder,name)
    fs.writeFileSync(file+'.json',JSON.stringify(set))
    fs.writeFileSync(file+'.half',bytes(half));fs.writeFileSync(file+'.depth',bytes(depth))
    fs.writeFileSync(file+'.rgba',Buffer.from(out.rgba,'base64'))
    console.log(name,set.size.join('x'),out.gpu)
  }
}finally{await browser.close()}

// 페이지 안에서 실행한다. 그림을 화소 그대로 쓰는 판 하나가 장면이다.
function develop(set){
  const {T,Film}=window.Page??Page,[w,h]=set.size
  const data=s=>Uint8Array.from(atob(s),c=>c.charCodeAt(0)).buffer
  const texture=(array,format,type)=>{const t=new T.DataTexture(array,w,h,format,type);t.needsUpdate=true;return t}
  const canvas=document.createElement('canvas')
  const renderer=new T.WebGLRenderer({canvas,antialias:false,alpha:false,stencil:false})
  renderer.toneMapping=T.NoToneMapping;renderer.outputColorSpace=T.SRGBColorSpace
  const film=new Film(renderer)
  renderer.setSize(w,h,false);film.resize(w,h,set.high,set.high?4:0)
  film.exposure=set.exposure;film.daylight=set.daylight
  const scene=new T.Scene(),camera=new T.PerspectiveCamera(60,w/h,set.near,set.far)
  const panel=new T.Mesh(new T.PlaneGeometry(2,2),new T.ShaderMaterial({
    glslVersion:T.GLSL3,depthFunc:T.AlwaysDepth,toneMapped:false,
    uniforms:{image:{value:texture(new Uint16Array(data(set.half)),T.RGBAFormat,T.HalfFloatType)},
      range:{value:texture(new Float32Array(data(set.depth)),T.RedFormat,T.FloatType)}},
    vertexShader:'void main(){gl_Position=vec4(position.xy,0.,1.);}',
    fragmentShader:`uniform sampler2D image,range;out vec4 colour;
      void main(){ivec2 p=ivec2(gl_FragCoord.xy);colour=texelFetch(image,p,0);gl_FragDepth=texelFetch(range,p,0).x;}`
  }))
  panel.frustumCulled=false;scene.add(panel)
  film.render(scene,camera)
  const gl=renderer.getContext(),rgba=new Uint8Array(w*h*4)
  gl.readPixels(0,0,w,h,gl.RGBA,gl.UNSIGNED_BYTE,rgba)
  const error=gl.getError()
  if(error)throw Error('WebGL '+error)
  let text=''
  for(let i=0;i<rgba.length;i+=32768)text+=String.fromCharCode(...rgba.subarray(i,i+32768))
  const info=gl.getExtension('WEBGL_debug_renderer_info')
  film.dispose();renderer.dispose()
  return {rgba:btoa(text),gpu:info?gl.getParameter(info.UNMASKED_RENDERER_WEBGL):''}
}
