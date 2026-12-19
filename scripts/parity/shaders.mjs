// Record every GLSL program the web build links while drawing the poses.
// node scripts/parity/shaders.mjs <결과 폴더> [포즈 id | 접두사* | @태그 ...]
// The pairs are the test data for native/metal/src/render/web/shaders/glsl.rs.
import {createHash} from 'node:crypto'
import {mkdir,writeFile} from 'node:fs/promises'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {loadPoses,selectPoses} from './poses.mjs'
import {captureWeb,openBrowser} from './web.mjs'

const [out,...names]=process.argv.slice(2)
if(!out){console.error('결과 폴더를 지정하세요.');process.exit(1)}
await mkdir(out,{recursive:true})
const web=(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,'')
const browser=await openBrowser(),open=browser.newContext.bind(browser),seen=new Set()
browser.newContext=async options=>{
  const context=await open(options)
  await context.exposeFunction('__program',async(vertex,fragment)=>{
    const hash=createHash('sha256').update(vertex).update(fragment).digest('hex').slice(0,12)
    if(seen.has(hash))return
    seen.add(hash)
    const name=(/SHADER_NAME (.+)/.exec(fragment)?.[1]??'unnamed').replace(/[^\w-]+/g,'_')
    await writeFile(join(out,name+'-'+hash+'.vert'),vertex)
    await writeFile(join(out,name+'-'+hash+'.frag'),fragment)
  })
  await context.addInitScript(()=>{
    const gl=WebGL2RenderingContext.prototype,source=gl.shaderSource,attach=gl.attachShader,link=gl.linkProgram
    const text=new WeakMap(),parts=new WeakMap()
    gl.shaderSource=function(s,t){text.set(s,t);return source.call(this,s,t)}
    gl.attachShader=function(p,s){
      const pair=parts.get(p)??{}
      pair[this.getShaderParameter(s,this.SHADER_TYPE)===this.VERTEX_SHADER?'vertex':'fragment']=text.get(s)
      parts.set(p,pair)
      return attach.call(this,p,s)
    }
    gl.linkProgram=function(p){const s=parts.get(p);window.__program(s.vertex,s.fragment);return link.call(this,p)}
  })
  return context
}
try{
  for(const pose of selectPoses(await loadPoses(),names)){
    await captureWeb(browser,pose,join(tmpdir(),'parity-shaders.jpg'),web)
    console.log(pose.id,seen.size)
  }
}finally{await browser.close()}
