// Save single draw calls of the web build with everything they read: linked
// GLSL, uniforms, vertex data, textures, fixed state, and the pixels WebGL
// makes of that one call. native/metal/examples/draw_replay.rs repeats them
// through the translated WGSL.
// node scripts/parity/draws.mjs <결과 폴더> <포즈 id> [--match 정규식] [--pass main|mirror|shadow] [--limit N]
// The expression is tested against "재질 키 | 재질 이름 | 물체 이름".
import assert from 'node:assert/strict'
import {createHash} from 'node:crypto'
import {mkdir,writeFile} from 'node:fs/promises'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {loadPoses,selectPoses} from './poses.mjs'
import {captureWeb,openBrowser} from './web.mjs'

const args=process.argv.slice(2),flags={match:'.',pass:'main',limit:'12'},words=[]
while(args.length){
  const a=args.shift()
  if(a.startsWith('--')){assert.ok(a.slice(2) in flags,a);flags[a.slice(2)]=args.shift()}else words.push(a)
}
const [out,...names]=words
if(!out||!names.length){console.error('결과 폴더와 포즈를 지정하세요.');process.exit(1)}
await mkdir(out,{recursive:true})

// Arrays cross over in pieces; they are too large for one return value.
const parts=new Map()
const browser=await openBrowser(),open=browser.newContext.bind(browser)
let pose,failure
browser.newContext=async options=>{
  const context=await open(options),page=await context.newPage()
  await context.exposeFunction('__part',(slot,data)=>{parts.set(slot,[...parts.get(slot)??[],Buffer.from(data,'base64')])})
  page.on('crash',()=>{console.error('페이지가 죽었습니다.');process.exit(1)})
  const shot=page.screenshot.bind(page)
  context.newPage=async()=>page
  // The scene has settled when the harness takes its picture.
  page.screenshot=async options=>{
    try{
      const records=await page.evaluate(record,{...flags,limit:+flags.limit})
      for(const [slot,list] of parts)if(slot[0]==='t'){await writeFile(join(out,pose.id+'--'+slot+'.tex'),Buffer.concat(list));parts.delete(slot)}
      for(const r of records){
        for(const t of Object.values(r.textures??{}))if(t&&/^t\d+$/.test(t.file)) t.file=pose.id+'--'+t.file+'.tex'
        if(r.error){console.log('건너뜀',r.label,r.error);continue}
        const body=Buffer.concat(parts.get(String(r.slot)));parts.delete(String(r.slot))
        assert.equal(body.length,r.bytes)
        const name=(r.label.split(' | ').find(v=>v&&v.length<60)??'draw').replace(/[^\w가-힣.-]+/g,'_')
        const id=pose.id+'--'+name+'-'+createHash('sha256').update(r.vertex+r.fragment+r.object).digest('hex').slice(0,6)
        await writeFile(join(out,id+'.json'),JSON.stringify({...r,pose:pose.id}))
        await writeFile(join(out,id+'.bin'),body)
        console.log(id,r.label,r.covered+'px',r.count+'×'+(r.instances??1))
      }
      if(!records.length)console.log(pose.id,'맞는 draw 없음')
    }catch(e){failure=e;console.error(pose.id,e)}
    return shot(options)
  }
  return context
}
try{
  const web=(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,'')
  for(pose of selectPoses(await loadPoses(),names))await captureWeb(browser,pose,join(tmpdir(),'parity-draws-'+process.pid+'.jpg'),web)
}finally{await browser.close()}
if(failure)process.exitCode=1

async function record({match,pass,limit}){
  const g=window.__parity,w=g.world,renderer=w.renderer,gl=renderer.getContext()
  gl.getExtension('EXT_color_buffer_float')
  const wanted=new RegExp(match),own=renderer.renderBufferDirect
  const [width,height]=[renderer.domElement.width,renderer.domElement.height]
  const proto=WebGL2RenderingContext.prototype
  const kinds=['drawElements','drawElementsInstanced','drawArrays','drawArraysInstanced']
  let current,visit
  for(const kind of kinds){
    gl[kind]=function(...a){
      proto[kind].apply(gl,a)
      if(current&&visit){const c=current;current=null;visit(c,kind,a)}
    }
  }
  renderer.renderBufferDirect=function(camera,scene,geometry,material,object,group){
    let key='';try{key=String(material.customProgramCacheKey())}catch{}
    const label=[key.length>80||/[{(\n]/.test(key)?'':key,material.name||material.type,object.name].join(' | ')
    const shadow=/Depth|Distance/.test(material.type)
    const place=shadow?'shadow':camera===w.camera||!camera.isPerspectiveCamera||renderer.getRenderTarget()?.width===width?'main':'mirror'
    if(place===pass&&wanted.test(label))current={label,camera,geometry,material,object}
    own.call(this,camera,scene,geometry,material,object,group)
    current=null
  }
  // A private half-float target with its own depth. Every other piece of
  // state is whatever three.js left for the call.
  const target=gl.createFramebuffer(),colour=gl.createTexture(),depth=gl.createRenderbuffer()
  function clean(f){
    const active=gl.getParameter(gl.ACTIVE_TEXTURE);gl.activeTexture(gl.TEXTURE0+15)
    const before=[gl.TEXTURE_2D,gl.TEXTURE_BINDING_2D],bound=gl.getParameter(before[1])
    const fb=gl.getParameter(gl.DRAW_FRAMEBUFFER_BINDING),rb=gl.getParameter(gl.READ_FRAMEBUFFER_BINDING)
    const pack=gl.getParameter(gl.PIXEL_PACK_BUFFER_BINDING);gl.bindBuffer(gl.PIXEL_PACK_BUFFER,null)
    try{return f()}finally{
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER,fb);gl.bindFramebuffer(gl.READ_FRAMEBUFFER,rb)
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER,pack)
      gl.bindTexture(before[0],bound);gl.activeTexture(active)
    }
  }
  const size=[0,0]
  function replay(kind,a,viewport){
    return clean(()=>{
      const [w,h]=viewport.slice(2)
      if(size[0]!==w||size[1]!==h){
        size[0]=w;size[1]=h
        gl.bindTexture(gl.TEXTURE_2D,colour)
        gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA16F,w,h,0,gl.RGBA,gl.HALF_FLOAT,null)
        gl.bindRenderbuffer(gl.RENDERBUFFER,depth);gl.renderbufferStorage(gl.RENDERBUFFER,gl.DEPTH_COMPONENT32F,w,h)
        gl.bindRenderbuffer(gl.RENDERBUFFER,null)
        gl.bindFramebuffer(gl.FRAMEBUFFER,target)
        gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,colour,0)
        gl.framebufferRenderbuffer(gl.FRAMEBUFFER,gl.DEPTH_ATTACHMENT,gl.RENDERBUFFER,depth)
      }
      gl.bindTexture(gl.TEXTURE_2D,null)
      gl.bindFramebuffer(gl.FRAMEBUFFER,target)
      const scissor=gl.isEnabled(gl.SCISSOR_TEST),mask=gl.getParameter(gl.DEPTH_WRITEMASK),colours=gl.getParameter(gl.COLOR_WRITEMASK)
      gl.disable(gl.SCISSOR_TEST);gl.depthMask(true);gl.colorMask(true,true,true,true)
      gl.clearBufferfv(gl.COLOR,0,[.25,.25,.25,0]);gl.clearBufferfv(gl.DEPTH,0,[1])
      gl.depthMask(mask);gl.colorMask(...colours)
      proto[kind].apply(gl,a)
      if(scissor)gl.enable(gl.SCISSOR_TEST)
      const pixels=new Float32Array(w*h*4)
      gl.readPixels(0,0,w,h,gl.RGBA,gl.FLOAT,pixels)
      return pixels
    })
  }
  const touched=p=>{let n=0;for(let i=0;i<p.length;i+=4)if(p[i]!==.25||p[i+1]!==.25||p[i+2]!==.25||p[i+3]!==0)n++;return n}
  // First frame: find the call that fills most pixels for each material.
  const best=new Map()
  visit=(c,kind,a)=>{
    const covered=touched(replay(kind,a,gl.getParameter(gl.VIEWPORT)))
    const id=c.material.id,old=best.get(id)
    if(covered&&(!old||old.covered<covered))best.set(id,{covered,object:c.object.id,geometry:c.geometry.id,start:a[kind.startsWith('drawElements')?3:1]})
  }
  w.render()
  const picks=[...best].sort((a,b)=>b[1].covered-a[1].covered).slice(0,limit)
  const chosen=new Map(picks)
  const records=[],jobs=[],known=new Map()
  visit=(c,kind,a)=>{
    const pick=chosen.get(c.material.id),start=a[kind.startsWith('drawElements')?3:1]
    if(!pick||pick.object!==c.object.id||pick.geometry!==c.geometry.id||pick.start!==start)return
    chosen.delete(c.material.id)
    let saved
    // Depth textures sampled as plain 2D (the film passes) are not readable.
    try{saved=save(c,kind,a)}catch(e){records.push({label:c.label,error:e.message});return}
    const {record,body}=saved
    record.covered=pick.covered;record.slot=records.length
    records.push(record)
    jobs.push([String(record.slot),body])
  }
  // One call per frame: a frame's worth of arrays does not fit in the page.
  const grab=visit
  for(let left=picks.length;left>0;left--){
    let taken=false
    visit=(c,kind,a)=>{if(taken)return;const n=records.length;grab(c,kind,a);taken=records.length>n}
    w.render()
    if(!taken)break
    for(const [slot,body] of jobs.splice(0))for(let at=0;at<body.size;at+=12e6){
      const text=await new Promise(ok=>{const r=new FileReader();r.onload=()=>ok(r.result);r.readAsDataURL(body.slice(at,at+12e6))})
      await window.__part(slot,text.slice(text.indexOf(',')+1))
    }
  }
  visit=null
  renderer.renderBufferDirect=own
  for(const kind of kinds)delete gl[kind]
  return records

  function save(c,kind,a){
    const blocks=[];let length=0
    const put=array=>{
      const bytes=new Uint8Array(array.buffer,array.byteOffset,array.byteLength).slice()
      const at=length;blocks.push(bytes);length+=bytes.length
      const tail=(16-length%16)%16;if(tail){blocks.push(new Uint8Array(tail));length+=tail}
      return {at,bytes:bytes.length}
    }
    const program=gl.getParameter(gl.CURRENT_PROGRAM)
    const source=Object.fromEntries(gl.getAttachedShaders(program).map(s=>
      [gl.getShaderParameter(s,gl.SHADER_TYPE)===gl.VERTEX_SHADER?'vertex':'fragment',gl.getShaderSource(s)]))
    const indexed=kind.startsWith('drawElements'),instanced=kind.endsWith('Instanced')
    const [mode,count]=indexed?a:[a[0],a[2]],instances=instanced?a[indexed?4:3]:null
    const viewport=[...gl.getParameter(gl.VIEWPORT)]
    // Index and vertex data, widened to 32 bits.
    let index=null,last=indexed?0:a[1]+count
    const array=gl.getParameter(gl.ARRAY_BUFFER_BINDING)
    if(indexed){
      const V={[gl.UNSIGNED_SHORT]:Uint16Array,[gl.UNSIGNED_INT]:Uint32Array,[gl.UNSIGNED_BYTE]:Uint8Array}[a[2]]
      const v=new V(count);gl.getBufferSubData(gl.ELEMENT_ARRAY_BUFFER,a[3],v)
      const wide=Uint32Array.from(v)
      for(const i of wide)if(i!==0xffffffff)last=Math.max(last,i+1)
      index=put(wide)
    }
    const attributes={}
    const total=gl.getProgramParameter(program,gl.ACTIVE_ATTRIBUTES)
    for(let i=0;i<total;i++){
      const info=gl.getActiveAttrib(program,i),first=gl.getAttribLocation(program,info.name)
      if(first<0)continue
      const columns=info.type===gl.FLOAT_MAT4?4:1,list=[]
      for(let k=0;k<columns;k++){
        const at=q=>gl.getVertexAttrib(first+k,q)
        if(!at(gl.VERTEX_ATTRIB_ARRAY_ENABLED)){list.push({fixed:[...at(gl.CURRENT_VERTEX_ATTRIB)]});continue}
        const [n,type,normal,divisor]=[at(gl.VERTEX_ATTRIB_ARRAY_SIZE),at(gl.VERTEX_ATTRIB_ARRAY_TYPE),at(gl.VERTEX_ATTRIB_ARRAY_NORMALIZED),at(gl.VERTEX_ATTRIB_ARRAY_DIVISOR)]
        const [V,scale]={[gl.FLOAT]:[Float32Array,1],[gl.UNSIGNED_BYTE]:[Uint8Array,255],[gl.BYTE]:[Int8Array,127],
          [gl.UNSIGNED_SHORT]:[Uint16Array,65535],[gl.SHORT]:[Int16Array,32767],[gl.UNSIGNED_INT]:[Uint32Array,4294967295],[gl.INT]:[Int32Array,2147483647]}[type]
        const step=at(gl.VERTEX_ATTRIB_ARRAY_STRIDE)||n*V.BYTES_PER_ELEMENT,offset=gl.getVertexAttribOffset(first+k,gl.VERTEX_ATTRIB_ARRAY_POINTER)
        const rows=divisor?Math.ceil(instances/divisor):last
        gl.bindBuffer(gl.ARRAY_BUFFER,at(gl.VERTEX_ATTRIB_ARRAY_BUFFER_BINDING))
        const raw=new Uint8Array(Math.max(0,(rows-1)*step+n*V.BYTES_PER_ELEMENT))
        gl.getBufferSubData(gl.ARRAY_BUFFER,offset,raw)
        const from=new V(raw.buffer,0,Math.floor(raw.length/V.BYTES_PER_ELEMENT)),jump=step/V.BYTES_PER_ELEMENT
        const wide=new Float32Array(rows*4)
        for(let r=0;r<rows;r++)for(let q=0;q<4;q++)
          wide[r*4+q]=q<n?normal?Math.max(-1,from[r*jump+q]/scale):from[r*jump+q]:q===3?1:0
        list.push({divisor,data:put(wide)})
      }
      attributes[info.name]=list
    }
    gl.bindBuffer(gl.ARRAY_BUFFER,array)
    const uniforms={},textures={}
    for(let i=0;i<gl.getProgramParameter(program,gl.ACTIVE_UNIFORMS);i++){
      const info=gl.getActiveUniform(program,i),many=/\[0\]$/.test(info.name),base=info.name.replace(/\[0\]$/,'')
      for(let k=0;k<info.size;k++){
        const name=many?base+'['+k+']':base,value=gl.getUniform(program,gl.getUniformLocation(program,name))
        const sampler={[gl.SAMPLER_2D]:['2d',gl.TEXTURE_2D,gl.TEXTURE_BINDING_2D],[gl.SAMPLER_2D_SHADOW]:['shadow',gl.TEXTURE_2D,gl.TEXTURE_BINDING_2D],
          [gl.SAMPLER_CUBE]:['cube',gl.TEXTURE_CUBE_MAP,gl.TEXTURE_BINDING_CUBE_MAP],[gl.SAMPLER_2D_ARRAY]:['array',gl.TEXTURE_2D_ARRAY,gl.TEXTURE_BINDING_2D_ARRAY]}[info.type]
        if(sampler)textures[many?base+'_'+k:base]=pixels(value,sampler)
        else (uniforms[base]??=[]).push(...typeof value==='object'?value:[+value])
      }
    }
    const on=q=>gl.isEnabled(q),at=q=>gl.getParameter(q)
    const state={depth:on(gl.DEPTH_TEST),write:at(gl.DEPTH_WRITEMASK),compare:at(gl.DEPTH_FUNC),
      cull:on(gl.CULL_FACE)?at(gl.CULL_FACE_MODE):null,clockwise:at(gl.FRONT_FACE)===gl.CW,
      offset:on(gl.POLYGON_OFFSET_FILL)?[at(gl.POLYGON_OFFSET_FACTOR),at(gl.POLYGON_OFFSET_UNITS)]:null,
      blend:on(gl.BLEND)?[at(gl.BLEND_SRC_RGB),at(gl.BLEND_DST_RGB),at(gl.BLEND_EQUATION_RGB),at(gl.BLEND_SRC_ALPHA),at(gl.BLEND_DST_ALPHA),at(gl.BLEND_EQUATION_ALPHA)]:null,
      mask:[...at(gl.COLOR_WRITEMASK)]}
    const result=put(replay(kind,a,viewport))
    return {record:{label:c.label,object:c.object.id,...source,mode,count,first:indexed?0:a[1],instances,index,attributes,uniforms,textures,state,
      size:viewport.slice(2),result,bytes:length},body:new Blob(blocks)}
  }

  function pixels(unit,[kind,target,binding]){
    return clean(()=>{
      const before=gl.getParameter(gl.ACTIVE_TEXTURE)
      gl.activeTexture(gl.TEXTURE0+unit)
      const texture=gl.getParameter(binding)
      gl.activeTexture(before)
      if(!texture)return null
      if(known.has(texture))return known.get(texture)
      const blocks=[];let length=0
      const put=v=>{const at=length;blocks.push(v);length+=v.byteLength;return {at,bytes:v.byteLength}}
      gl.activeTexture(gl.TEXTURE0+14)
      const held=gl.getParameter(binding);gl.bindTexture(target,texture)
      const of=q=>gl.getTexParameter(target,q)
      const sampler={wrap:[of(gl.TEXTURE_WRAP_S),of(gl.TEXTURE_WRAP_T)],mag:of(gl.TEXTURE_MAG_FILTER),min:of(gl.TEXTURE_MIN_FILTER),
        anisotropy:gl.getExtension('EXT_texture_filter_anisotropic')?of(0x84FE):1,compare:of(gl.TEXTURE_COMPARE_FUNC)}
      const faces=kind==='cube'?6:1,levels=[]
      const extents=extent(kind)
      if(!extents){gl.bindTexture(target,held);throw Error('텍스처 크기를 알 수 없음: '+kind)}
      const [w,h,layers]=extents,immutable=of(gl.TEXTURE_IMMUTABLE_FORMAT)?of(gl.TEXTURE_IMMUTABLE_LEVELS):99
      const count=sampler.min===gl.LINEAR||sampler.min===gl.NEAREST?1:Math.min(immutable,1+Math.floor(Math.log2(Math.max(w,h))))
      const fb=gl.createFramebuffer();gl.bindFramebuffer(gl.FRAMEBUFFER,fb)
      let format=kind==='shadow'?'depth':''
      levels:for(let level=0;level<count;level++){
        const lw=Math.max(1,w>>level),lh=Math.max(1,h>>level),list=[]
        for(let face=0;face<(kind==='array'?layers:faces);face++){
          if(kind==='shadow'){list.push(put(depthPixels(texture,lw,lh)));continue}
          if(kind==='array')gl.framebufferTextureLayer(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,texture,level,face)
          else gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,kind==='cube'?gl.TEXTURE_CUBE_MAP_POSITIVE_X+face:target,texture,level)
          const status=gl.checkFramebufferStatus(gl.FRAMEBUFFER)
          if(status!==gl.FRAMEBUFFER_COMPLETE&&level)break levels // the chain ends early
          if(status!==gl.FRAMEBUFFER_COMPLETE)throw Error('읽을 수 없는 텍스처 '+kind+' '+level+' '+status)
          if(!format){
            const ask=q=>gl.getFramebufferAttachmentParameter(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,q)
            format=ask(gl.FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE)===gl.FLOAT?'f32':ask(gl.FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING)===gl.SRGB?'srgb':'u8'
          }
          const data=format==='f32'?new Float32Array(lw*lh*4):new Uint8Array(lw*lh*4)
          gl.readPixels(0,0,lw,lh,gl.RGBA,format==='f32'?gl.FLOAT:gl.UNSIGNED_BYTE,data)
          list.push(put(data))
        }
        levels.push(list)
      }
      gl.deleteFramebuffer(fb);gl.activeTexture(gl.TEXTURE0+14);gl.bindTexture(target,held)
      const image={file:'t'+known.size,kind,format,size:[w,h],levels,sampler}
      // Half-float targets such as the bloom chain are redrawn within a frame.
      known.set(format==='f32'&&kind==='2d'?image:texture,image);jobs.push([image.file,new Blob(blocks)])
      return image
    })
  }
  // WebGL2 cannot ask a texture for its size. GLSL can: textureSize().
  function extent(kind){
    const tool=window.__size??=(()=>{
      const make=(type,text)=>{const s=gl.createShader(type);gl.shaderSource(s,text);gl.compileShader(s);return s}
      const programs={},out={}
      for(const [kind,name] of [['2d','sampler2D'],['cube','samplerCube'],['array','sampler2DArray'],['shadow','sampler2DShadow']]){
        const p=gl.createProgram()
        gl.attachShader(p,make(gl.VERTEX_SHADER,'#version 300 es\nvoid main(){gl_Position=vec4(vec2(gl_VertexID&1,gl_VertexID>>1)*4.-1.,0.,1.);}'))
        gl.attachShader(p,make(gl.FRAGMENT_SHADER,`#version 300 es
precision highp float;precision highp int;precision highp ${name};uniform ${name} t;out vec4 o;
void main(){o=vec4(textureSize(t,0)${kind==='array'?'':',0'},0);}`))
        gl.linkProgram(p);programs[kind]=p
      }
      const c=gl.createTexture(),held=gl.getParameter(gl.TEXTURE_BINDING_2D)
      gl.bindTexture(gl.TEXTURE_2D,c);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,1,1,0,gl.RGBA,gl.FLOAT,null)
      out.fb=gl.createFramebuffer();gl.bindFramebuffer(gl.FRAMEBUFFER,out.fb)
      gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,c,0)
      gl.bindTexture(gl.TEXTURE_2D,held)
      return {...out,programs,vao:gl.createVertexArray()}
    })()
    const value=new Float32Array(4)
    bare(1,1,tool.fb,tool.programs[kind],tool.vao,()=>gl.uniform1i(gl.getUniformLocation(tool.programs[kind],'t'),14))
    gl.readPixels(0,0,1,1,gl.RGBA,gl.FLOAT,value)
    return value[0]?[value[0],value[1],value[2]]:null
  }
  function bare(w,h,fb,program,vao,set){
    const keep=[gl.getParameter(gl.CURRENT_PROGRAM),gl.getParameter(gl.VERTEX_ARRAY_BINDING),[...gl.getParameter(gl.VIEWPORT)],[...gl.getParameter(gl.COLOR_WRITEMASK)]]
    const flags=[gl.DEPTH_TEST,gl.BLEND,gl.CULL_FACE,gl.SCISSOR_TEST,gl.POLYGON_OFFSET_FILL].filter(q=>gl.isEnabled(q))
    for(const q of flags)gl.disable(q)
    gl.bindFramebuffer(gl.FRAMEBUFFER,fb);gl.useProgram(program);gl.bindVertexArray(vao)
    gl.viewport(0,0,w,h);gl.colorMask(true,true,true,true);set()
    proto.drawArrays.call(gl,gl.TRIANGLES,0,3)
    gl.useProgram(keep[0]);gl.bindVertexArray(keep[1]);gl.viewport(...keep[2]);gl.colorMask(...keep[3])
    for(const q of flags)gl.enable(q)
  }
  function depthPixels(texture,w,h){
    const make=(type,text)=>{const s=gl.createShader(type);gl.shaderSource(s,text);gl.compileShader(s);return s}
    const p=gl.createProgram()
    gl.attachShader(p,make(gl.VERTEX_SHADER,'#version 300 es\nvoid main(){gl_Position=vec4(vec2(gl_VertexID&1,gl_VertexID>>1)*4.-1.,0.,1.);}'))
    gl.attachShader(p,make(gl.FRAGMENT_SHADER,'#version 300 es\nprecision highp float;uniform highp sampler2D t;out vec4 o;void main(){o=texelFetch(t,ivec2(gl_FragCoord.xy),0);}'))
    gl.linkProgram(p)
    const c=gl.createTexture(),fb=gl.createFramebuffer(),vao=gl.createVertexArray()
    gl.activeTexture(gl.TEXTURE0+13)
    const held=gl.getParameter(gl.TEXTURE_BINDING_2D)
    gl.bindTexture(gl.TEXTURE_2D,c);gl.texImage2D(gl.TEXTURE_2D,0,gl.R32F,w,h,0,gl.RED,gl.FLOAT,null)
    gl.bindFramebuffer(gl.FRAMEBUFFER,fb);gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,c,0)
    gl.activeTexture(gl.TEXTURE0+14)
    const [mode,min,mag]=[gl.TEXTURE_COMPARE_MODE,gl.TEXTURE_MIN_FILTER,gl.TEXTURE_MAG_FILTER].map(q=>gl.getTexParameter(gl.TEXTURE_2D,q))
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_COMPARE_MODE,gl.NONE)
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST)
    bare(w,h,fb,p,vao,()=>gl.uniform1i(gl.getUniformLocation(p,'t'),14))
    const wide=new Float32Array(w*h*4);gl.readPixels(0,0,w,h,gl.RGBA,gl.FLOAT,wide)
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_COMPARE_MODE,mode)
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,min);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,mag)
    gl.activeTexture(gl.TEXTURE0+13);gl.bindTexture(gl.TEXTURE_2D,held);gl.activeTexture(gl.TEXTURE0+14)
    gl.deleteFramebuffer(fb);gl.deleteTexture(c);gl.deleteProgram(p);gl.deleteVertexArray(vao)
    const out=new Float32Array(w*h);for(let i=0;i<out.length;i++)out[i]=wide[i*4]
    return out
  }
}
