// 장면을 묶음(.scn)으로 바꾼다. 형식은 docs/metal-parity/scn-format.md.
import * as T from 'three'
import {clean} from './dom.js'

const typeNames=new Map([[Float32Array,'f32'],[Float64Array,'f64'],[Uint32Array,'u32'],[Int32Array,'i32'],
  [Uint16Array,'u16'],[Int16Array,'i16'],[Uint8Array,'u8'],[Uint8ClampedArray,'u8'],[Int8Array,'i8']])
const sides={[T.FrontSide]:'front',[T.BackSide]:'back',[T.DoubleSide]:'double'}
const blends={[T.NoBlending]:'none',[T.NormalBlending]:'normal',[T.AdditiveBlending]:'additive',[T.SubtractiveBlending]:'subtractive',
  [T.MultiplyBlending]:'multiply',[T.CustomBlending]:'custom'}
const depths={[T.NeverDepth]:'never',[T.AlwaysDepth]:'always',[T.LessDepth]:'less',[T.LessEqualDepth]:'less-equal',[T.EqualDepth]:'equal',
  [T.GreaterEqualDepth]:'greater-equal',[T.GreaterDepth]:'greater',[T.NotEqualDepth]:'not-equal'}
const wraps={[T.RepeatWrapping]:'repeat',[T.ClampToEdgeWrapping]:'clamp',[T.MirroredRepeatWrapping]:'mirror'}
const filters={[T.NearestFilter]:'nearest',[T.LinearFilter]:'linear',[T.NearestMipmapNearestFilter]:'nearest-mip-nearest',
  [T.LinearMipmapNearestFilter]:'linear-mip-nearest',[T.NearestMipmapLinearFilter]:'nearest-mip-linear',[T.LinearMipmapLinearFilter]:'linear-mip-linear'}
const formats={[T.RGBAFormat]:'rgba',[T.RedFormat]:'r',[T.RGFormat]:'rg'}
const pixelTypes={[T.UnsignedByteType]:'u8',[T.HalfFloatType]:'f16',[T.FloatType]:'f32'}
const shaderOf={MeshDepthMaterial:'depth',MeshDistanceMaterial:'distance',MeshNormalMaterial:'normal',MeshBasicMaterial:'basic',
  MeshLambertMaterial:'lambert',MeshPhongMaterial:'phong',MeshToonMaterial:'toon',MeshStandardMaterial:'physical',
  MeshPhysicalMaterial:'physical',MeshMatcapMaterial:'matcap',LineBasicMaterial:'basic',LineDashedMaterial:'dashed',
  PointsMaterial:'points',ShadowMaterial:'shadow',SpriteMaterial:'sprite'}
const mapNames=['map','normalMap','roughnessMap','metalnessMap','emissiveMap','alphaMap','aoMap','bumpMap','lightMap','envMap']
const scalars=['emissiveIntensity','roughness','metalness','opacity','transparent','alphaTest','forceSinglePass','depthWrite','depthTest',
  'colorWrite','vertexColors','fog','toneMapped','bumpScale','aoMapIntensity','envMapIntensity','flatShading','size','sizeAttenuation']
const kinds=['geometry','instances','image','texture','target','probe','material','light','draw']
const plainCompile=T.Material.prototype.onBeforeCompile
const plainRender=T.Material.prototype.onBeforeRender
const num=v=>Number.isFinite(v)?v:v>0?1e308:v<0?-1e308:0
const hash=text=>{let h=0x811c9dc5;for(let i=0;i<text.length;i++)h=Math.imul(h^text.charCodeAt(i),0x01000193);return (h>>>0).toString(16).padStart(8,'0')}
/** 셰이더 원문의 64비트 식별값. 장면과 실행 순서에 상관없이 같다. */
export const identity=text=>{
  let a=0xdeadbeef,b=0x41c6ce57
  for(let i=0;i<text.length;i++){const c=text.charCodeAt(i);a=Math.imul(a^c,2654435761);b=Math.imul(b^c,1597334677)}
  a=Math.imul(a^a>>>16,2246822507)^Math.imul(b^b>>>13,3266489909)
  b=Math.imul(b^b>>>16,2246822507)^Math.imul(a^a>>>13,3266489909)
  return (b>>>0).toString(16).padStart(8,'0')+(a>>>0).toString(16).padStart(8,'0')
}
const sphere=s=>s?[s.center.x,s.center.y,s.center.z,s.radius].map(num):null
const sameMatrix=(a,b)=>{for(let i=0;i<16;i++)if(a[i]!==b[i])return false;return true}
// NaN은 자기 자신과 같게 본다. 매 프레임 물체마다 불리므로 콜백 없이 돈다.
const equal=(a,b)=>{
  const n=a.length
  if(n!==b.length)return false
  for(let i=0;i<n;i++)if(a[i]!==b[i]&&(a[i]===a[i]||b[i]===b[i]))return false
  return true
}
const keepDead=600

export class Packer{
  constructor(renderer){
    this.renderer=renderer
    this.probeOf=new Map()
    this.seq=0;this.drawSerial=0;this.imageSerial=0;this.probeSerial=0
    this.programs=new Map();this.known=new Set()
    this.sent={geometry:new Map(),instances:new Map(),image:new Map(),texture:new Map(),target:new Map(),probe:new Map(),material:new Map()}
    this.objects=new Map()
    this.images=new WeakMap()
    this.lists=new Map()
    this.passes=[]
    this.compiled=new WeakMap()
    this.frame={}
    this.state={}
    this.native=null
    this.clearOut()
  }
  clearOut(){
    this.out={geometry:[],instances:[],image:[],texture:[],target:[],probe:[],program:[],material:[],light:[],draw:[],pass:[]}
    this.gone=Object.fromEntries(kinds.map(k=>[k,[]]))
    this.chunks=[];this.length=0;this.placed=new Map()
    this.moved=new Map()
  }
  // --- 이진 덩어리 ---
  array(data,size,extra){
    const key=this.placed.get(data)
    let at=key
    if(at===undefined){
      at=this.length
      this.chunks.push([at,data])
      this.length+=data.byteLength+15&~15
      this.placed.set(data,at)
    }
    const type=typeNames.get(data.constructor)
    if(!type)throw Error('배열 형식 '+data.constructor.name)
    return {at,bytes:data.byteLength,type,size,count:data.length/size,...extra}
  }
  attribute(a){
    const extra={}
    if(a.normalized)extra.normalized=true
    if(a.isInstancedBufferAttribute||a.data?.isInstancedInterleavedBuffer)extra.instanced=a.meshPerAttribute??a.data?.meshPerAttribute??1
    if(!a.isInterleavedBufferAttribute)return this.array(a.array,a.itemSize,extra)
    const {array,stride}=a.data,n=a.count,flat=new array.constructor(n*a.itemSize)
    for(let i=0;i<n;i++)for(let j=0;j<a.itemSize;j++)flat[i*a.itemSize+j]=array[i*stride+a.offset+j]
    return this.array(flat,a.itemSize,extra)
  }
  // --- 지오메트리와 인스턴스 ---
  geometry(g){
    let e=this.sent.geometry.get(g.id)
    const versions=[]
    const note=a=>versions.push(a,a.isInterleavedBufferAttribute?a.data.version:a.version)
    for(const name in g.attributes)note(g.attributes[name])
    if(g.index)note(g.index)
    for(const name in g.morphAttributes)for(const a of g.morphAttributes[name])note(a)
    versions.push(g.drawRange.start,g.drawRange.count,g.groups.length,g.instanceCount)
    if(g.boundingSphere===null&&g.attributes.position)g.computeBoundingSphere()
    if(g.boundingSphere){const {center:c,radius}=g.boundingSphere;versions.push(c.x,c.y,c.z,radius)}
    if(e){
      e.seen=this.seq
      if(equal(versions,e.versions))return g.id
      e.versions=versions;e.version++
    }else{
      this.sent.geometry.set(g.id,e={versions,version:1,seen:this.seq})
      this.listen(e,g,()=>this.drop('geometry',g.id))
    }
    const attributes={}
    for(const name in g.attributes)attributes[name]=this.attribute(g.attributes[name])
    const morphs=Object.keys(g.morphAttributes)
    this.out.geometry.push({id:g.id,version:e.version,attributes,index:g.index?this.attribute(g.index):null,
      groups:g.groups.map(q=>[q.start,num(q.count),q.materialIndex??0]),
      range:[g.drawRange.start,Number.isFinite(g.drawRange.count)?g.drawRange.count:null],
      instanceCount:g.isInstancedBufferGeometry?Number.isFinite(g.instanceCount)?g.instanceCount:null:null,
      sphere:sphere(g.boundingSphere),
      morph:morphs.length?{relative:!!g.morphTargetsRelative,attributes:Object.fromEntries(morphs.map(k=>[k,g.morphAttributes[k].map(a=>this.attribute(a))]))}:null})
    for(const a of [...Object.values(g.attributes),g.index])(a?.data??a)?.clearUpdateRanges?.()
    return g.id
  }
  instances(o){
    const m=o.instanceMatrix,c=o.instanceColor,w=o.morphTexture
    if(o.boundingSphere===null)o.computeBoundingSphere()
    let e=this.sent.instances.get(o.id)
    const {center:p,radius}=o.boundingSphere
    const now=[m,m.version,c,c?.version,w,w?.version,o.count,radius,p.x,p.y,p.z]
    if(e){
      e.seen=this.seq
      if(equal(now,e.now))return o.id
    }
    // 자리를 넉넉히 잡은 배열이 많다. 쓰는 만큼만 보내고 모자라면 두 배로 늘려 다시 보낸다.
    const count=Math.min(o.count,m.count),full=!e||e.now[0]!==m||e.now[2]!==c||count>e.room
    const room=full?Math.min(m.count,Math.max(16,1<<Math.ceil(Math.log2(count||1)))):e.room
    const record={id:o.id,version:(e?.version??0)+1,count,capacity:room}
    const part=(a,old)=>{
      if(full)return {ref:this.array(a.array.subarray(0,room*a.itemSize),a.itemSize),ranges:null}
      const size=a.itemSize,end=count*size,valid=e.valid*size
      if(a.version!==old&&!a.updateRanges.length)return {ref:this.array(a.array.subarray(0,end),size),ranges:null}
      const ranges=a.version===old?[]:a.updateRanges.map(r=>[r.start,Math.min(end,r.start+r.count)-r.start]).filter(r=>r[1]>0)
      // 개수가 늘면 아직 보내지 않은 뒤쪽도 보낸다.
      if(end>valid)ranges.push([valid,end-valid])
      const data=new a.array.constructor(ranges.reduce((n,r)=>n+r[1],0))
      let at=0;for(const [start,n] of ranges){data.set(a.array.subarray(start,start+n),at);at+=n}
      return {ref:this.array(data,size),ranges}
    }
    const matrix=part(m,e?.now[1]),color=c?part(c,e?.now[3]):null
    const touched=!full&&(m.version!==e.now[1]||c&&c.version!==e.now[3])
    const valid=full?room:touched?count:Math.max(e.valid,count)
    record.matrix=matrix.ref;record.color=color?.ref??null
    if(!full)record.ranges={matrix:matrix.ranges,color:color?.ranges??null}
    record.morph=w?{weights:this.array(w.source.data.data,w.source.data.width),size:w.source.data.width}:null
    record.sphere=sphere(o.boundingSphere)
    m.clearUpdateRanges();c?.clearUpdateRanges()
    if(e){e.now=now;e.version++;e.room=room;e.valid=valid}
    else this.sent.instances.set(o.id,e={now,version:1,seen:this.seq,room,valid})
    // 같은 묶음 안에서 두 번 바뀌면 부분 갱신이 이어지도록 둘 다 남긴다.
    this.out.instances.push(record)
    return o.id
  }
  // --- 텍스처 ---
  imageId(data){
    if(!data)return null
    let id=this.images.get(data)
    if(id===undefined)this.images.set(data,id=++this.imageSerial)
    return id
  }
  encode(op){
    if(op===null||typeof op!=='object')return op
    if(Array.isArray(op))return op.map(v=>this.encode(v))
    if(op.pixels)return {pixels:{width:op.pixels.width,height:op.pixels.height,data:this.array(op.pixels.data,4)}}
    if(op.getContext){this.canvas(op);return {canvas:this.imageId(op)}}
    if('src' in op){this.file(op);return {image:this.imageId(op)}}
    if(ArrayBuffer.isView(op))return [...op]
    return op
  }
  canvas(c,version=0){
    const id=this.imageId(c),r=c.recorder
    let e=this.sent.image.get(id)
    if(e){e.seen=this.seq;if(e.version===version&&!r?.ops.length&&!r?.cleared)return id}
    else this.sent.image.set(id,e={version:-1,seen:this.seq,serial:0})
    // 받는 쪽이 지웠거나 처음 보는 캔버스면 지금 모습을 만드는 명령 전부를 보낸다.
    const reset=!r||r.cleared||!e.serial
    const ops=r?(reset?r.log:r.ops).map(op=>this.encode(op)):[]
    if(r){r.ops=[];r.cleared=false}
    e.version=version;e.serial++
    const pixels=r?.real&&c.width&&c.height?this.array(r.real.getImageData(0,0,c.width,c.height).data,4):null
    const record={id,version:e.serial,kind:'canvas',width:c.width,height:c.height,opaque:r?.options?.alpha===false,reset,ops,pixels}
    this.out.image.push(record)
    return id
  }
  file(img){
    const id=this.imageId(img),e=this.sent.image.get(id)
    if(e){e.seen=this.seq;return id}
    this.sent.image.set(id,{version:0,seen:this.seq})
    this.out.image.push({id,version:1,kind:'file',path:img.path?clean(img.path):clean(img.currentSrc||img.src),width:img.width,height:img.height})
    return id
  }
  data(t){
    const d=t.source.data,id=this.imageId(d)
    let e=this.sent.image.get(id)
    if(e){e.seen=this.seq;if(e.version===t.source.version)return id}
    else this.sent.image.set(id,e={seen:this.seq,serial:0})
    e.version=t.source.version;e.serial++
    const format=formats[t.format],type=pixelTypes[t.type]
    if(!format||!type)throw Error('텍스처 형식 '+t.format+'/'+t.type)
    this.out.image.push({id,version:e.serial,kind:'data',width:d.width,height:d.height,format,type,
      pixels:this.array(d.data,{rgba:4,rg:2,r:1}[format])})
    return id
  }
  target(target){
    const id=target.texture.id,now=[target.width,target.height].join()
    let e=this.sent.target.get(id)
    if(e){e.seen=this.seq;if(e.now===now)return id}
    else{
      this.sent.target.set(id,e={version:0,seen:this.seq})
      this.listen(e,target,()=>this.drop('target',id))
    }
    e.now=now
    this.out.target.push({id,kind:target.isWebGLCubeRenderTarget?'cube':'2d',width:target.width,height:target.height,
      type:pixelTypes[target.texture.type]??'u8',samples:target.samples,colorSpace:target.texture.colorSpace===T.SRGBColorSpace?'srgb':'linear'})
    return id
  }
  texture(t){
    if(t.isRenderTargetTexture&&t.renderTarget)this.target(t.renderTarget)
    const d=t.source.data
    if(!t.isRenderTargetTexture&&(!d||d.complete===false||!t.version))return null
    if(t.matrixAutoUpdate)t.updateMatrix()
    let image
    if(t.isRenderTargetTexture){
      image=this.imageId(t)
      const e=this.sent.image.get(image)
      if(e)e.seen=this.seq
      else{this.sent.image.set(image,{version:0,seen:this.seq});this.out.image.push({id:image,version:1,kind:'target',target:t.id,width:d.width,height:d.height})}
    }else if(d.getContext)image=this.canvas(d,t.source.version)
    else if(d.path||'src' in d)image=this.file(d)
    else image=this.data(t)
    const record={id:t.id,image,name:t.name,colorSpace:t.colorSpace===T.SRGBColorSpace?'srgb':'linear',wrap:[wraps[t.wrapS],wraps[t.wrapT]],
      mag:filters[t.magFilter],min:filters[t.minFilter],anisotropy:t.anisotropy,flipY:t.flipY,mipmaps:t.generateMipmaps,premultiply:t.premultiplyAlpha,
      channel:t.channel,matrix:t.matrix.elements.slice()}
    const text=JSON.stringify(record)
    let e=this.sent.texture.get(t.id)
    if(e){e.seen=this.seq;if(e.text===text)return t.id}
    else{
      this.sent.texture.set(t.id,e={version:0,seen:this.seq})
      this.listen(e,t,()=>this.drop('texture',t.id))
    }
    e.text=text;e.version++
    this.out.texture.push({...record,version:e.version})
    return t.id
  }
  probe(t){
    if(!t)return null
    const r=this.probeOf.get(t)
    if(!r)return null
    r.id??=++this.probeSerial
    const record={id:r.id,kind:r.kind}
    if(r.kind==='equirect')record.image=r.map.source.data.path?this.file(r.map.source.data):this.data(r.map)
    if(r.kind==='cube')record.target=r.map.renderTarget?this.target(r.map.renderTarget):r.map.id
    if(r.kind==='blend')Object.assign(record,{base:this.probe(r.base),station:this.probe(r.station),weight:r.weight,yaw:r.yaw})
    const text=JSON.stringify(record),e=this.sent.probe.get(r.id)
    if(e){e.seen=this.seq;if(e.text===text)return r.id;e.text=text}
    else this.sent.probe.set(r.id,{text,seen:this.seq})
    this.out.probe.push(record)
    return r.id
  }
  dropProbe(t){
    const r=this.probeOf.get(t)
    this.probeOf.delete(t)
    if(r?.id&&this.sent.probe.delete(r.id))this.gone.probe.push(r.id)
  }
  // --- 재질 ---
  compile(m){
    const old=this.compiled.get(m)
    if(old&&old.version===m.version)return old
    const base=m.isShaderMaterial?m:T.ShaderLib[shaderOf[m.type]]
    const patched=m.onBeforeCompile!==plainCompile
    const own=m.isShaderMaterial
    const shader={name:m.type,uniforms:own?m.uniforms:T.UniformsUtils.clone(base.uniforms),vertexShader:base.vertexShader,fragmentShader:base.fragmentShader,defines:m.defines}
    const standard=own?{}:{...shader.uniforms}
    if(patched)m.onBeforeCompile(shader,this.renderer)
    const uniforms={}
    for(const name in shader.uniforms)if(own||shader.uniforms[name]!==standard[name])uniforms[name]=shader.uniforms[name]
    let program=null,code=null
    if(own||patched){
      const text=shader.vertexShader+'\0'+shader.fragmentShader
      code=identity(text);program=this.programs.get(text)
      if(program===undefined){
        this.programs.set(text,program=this.programs.size+1)
      }
      if(!this.known.has(program)){
        this.known.add(program)
        this.out.program.push({id:program,hash:code,vertex:shader.vertexShader,fragment:shader.fragmentShader})
      }
    }
    let key=''
    if(patched){key=String(m.customProgramCacheKey());if(/[{(\n]/.test(key)||key.length>80)key='src:'+hash(shader.vertexShader+shader.fragmentShader)}
    else if(own)key='shader:'+(m.name||hash(shader.vertexShader+shader.fragmentShader))
    const result={version:m.version,uniforms,program,key,hash:code}
    this.compiled.set(m,result)
    if(!old)m.addEventListener('dispose',()=>this.compiled.delete(m))
    return result
  }
  uniform(v){
    if(v===null||v===undefined)return null
    if(typeof v==='number')return num(v)
    if(typeof v==='boolean')return v
    if(v.isTexture){const id=this.probeOf.has(v)?null:this.texture(v);return {texture:id}}
    if(v.isColor)return [v.r,v.g,v.b]
    if(v.isMatrix4||v.isMatrix3)return v.elements.slice()
    if(v.toArray)return v.toArray()
    if(ArrayBuffer.isView(v))return [...v]
    if(Array.isArray(v))return v.map(x=>this.uniform(x))
    return null
  }
  material(m){
    let e=this.sent.material.get(m.id)
    if(e?.done===this.seq)return m.id
    const {uniforms,program,key,hash}=this.compile(m)
    const record={id:m.id,type:m.type,name:m.name,key,program,hash}
    if(m.color)record.color=m.color.toArray()
    if(m.emissive)record.emissive=m.emissive.toArray()
    for(const name of scalars)if(m[name]!==undefined)record[name]=m[name]
    record.side=sides[m.side];record.shadowSide=m.shadowSide===null?null:sides[m.shadowSide]
    record.blending=blends[m.blending]
    record.blend=m.blending===T.CustomBlending?[m.blendSrc,m.blendDst,m.blendEquation,m.blendSrcAlpha,m.blendDstAlpha,m.blendEquationAlpha]:null
    record.depthFunc=depths[m.depthFunc]
    record.polygonOffset=m.polygonOffset?[m.polygonOffsetFactor,m.polygonOffsetUnits]:null
    if(m.normalScale)record.normalScale=m.normalScale.toArray()
    record.maps={}
    for(const name of mapNames)if(m[name]?.isTexture&&!this.probeOf.has(m[name])){const id=this.texture(m[name]);if(id)record.maps[name]=id}
    record.uniforms={}
    for(const name in uniforms)record.uniforms[name]=this.uniform(uniforms[name].value)
    record.defines=m.defines??{}
    const text=JSON.stringify(record)
    if(!e){
      this.sent.material.set(m.id,e={version:0})
      this.listen(e,m,()=>this.drop('material',m.id))
    }
    e.done=e.seen=this.seq
    if(e.text!==text){e.text=text;e.version++;this.out.material.push({...record,version:e.version})}
    return m.id
  }
  listen(e,source,call){
    e.source=source;e.heard=call
    source.addEventListener('dispose',call)
  }
  // 단위 상자처럼 모듈이 쥔 형상은 장면보다 오래 산다. 기록을 지울 때 듣개도 떼지 않으면
  // 그 형상이 이 Packer를, Packer가 지난 장면 전체를 붙잡는다.
  forget(kind,id){
    const e=this.sent[kind].get(id)
    if(!e)return false
    e.source?.removeEventListener('dispose',e.heard)
    return this.sent[kind].delete(id)
  }
  drop(kind,id){
    if(this.forget(kind,id))this.gone[kind].push(id)
  }
  /** 장면이 끝났다. 바깥에서 닿을 수 있는 참조를 모두 끊는다.
   * 이어받은 Packer와 나눠 쓰는 표가 있으므로 비우지 않고 새 표로 바꾼다. */
  release(){
    for(const kind in this.sent)for(const id of [...this.sent[kind].keys()])this.forget(kind,id)
    this.objects=new Map();this.probeOf=new Map();this.lists=new Map();this.images=new WeakMap();this.compiled=new WeakMap()
    this.live=new Set();this.shown=new Map();this.skipped=new Set();this.primed=new WeakSet();this.passes=[];this.scene=undefined
    this.clearOut()
  }
  // --- 그리는 물체 ---
  object(o,group){
    let e=this.objects.get(o)
    if(!e)this.objects.set(o,e={world:new Float64Array(16),ids:[],fields:[],pending:false})
    e.live=this.seq
    const list=Array.isArray(o.material),morph=o.morphTargetInfluences
    const fields=e.next??=[]
    fields.length=0
    fields.push(o.geometry,o.geometry.groups.length,o.renderOrder,o.layers.mask,o.castShadow,o.receiveShadow,o.frustumCulled,group,o.customDepthMaterial)
    if(list)fields.push(...o.material);else fields.push(o.material)
    if(morph&&!o.isInstancedMesh)fields.push(...morph)
    const same=equal(fields,e.fields)
    const moved=!sameMatrix(e.world,o.matrixWorld.elements)
    if(moved)e.world.set(o.matrixWorld.elements)
    if(!same){
      e.next=e.fields;e.fields=fields;e.dirty=true;e.group=group
      const parts=list?o.geometry.groups.filter(g=>o.material[g.materialIndex]).map(g=>[o.material[g.materialIndex],[g.start,num(g.count)]]):[[o.material,null]]
      e.parts=parts
      while(e.ids.length<parts.length)e.ids.push(++this.drawSerial)
      for(const id of e.ids.splice(parts.length))if(e.sent)this.gone.draw.push(id)
    }else if(moved)for(const id of e.ids)this.moved.set(id,e)
    return e
  }
  project(o,camera,group,pass){
    if(!o.visible)return
    if(this.skipped.has(o))return this.prime(o)
    if(o.layers.test(camera.layers)){
      if(o.isGroup)group=o.renderOrder
      else if(o.isLOD){if(o.autoUpdate)o.update(camera)}
      else if(o.isLight)pass.lights.push(this.light(o))
      else if(o.isMesh||o.isLine||o.isPoints||o.isSprite){
        // 변경 검사는 take()에서 물체마다 한 번만 한다. 여기서는 무엇이 보이는지만 적는다.
        const m=o.material
        if(Array.isArray(m)){for(const x of m)if(x.visible&&x.onBeforeRender!==plainRender)x.onBeforeRender(this.renderer,pass.scene,camera,o.geometry,o,null)}
        else if(m.visible&&m.onBeforeRender!==plainRender)m.onBeforeRender(this.renderer,pass.scene,camera,o.geometry,o,null)
        this.shown.set(o,group)
        pass.list.push(o)
      }
    }
    for(const child of o.children)this.project(child,camera,group,pass)
  }
  shown=new Map()
  /** 이식한 코드가 대신 그리는 물체의 뿌리. 이 나무는 어느 패스에도 넣지 않는다. */
  skipped=new Set()
  primed=new WeakSet()
  // 렌더러는 이식한 재질의 셰이더 원문을 이름이 같은 웹 재질에서 얻으므로 재질은 한 번 보낸다.
  prime(root){
    if(this.primed.has(root))return
    this.primed.add(root)
    root.traverse(o=>{
      for(const m of [o.material,o.customDepthMaterial].flat())if(m)this.live.add(m)
    })
  }
  live=new Set()
  light(o){
    const p=o.matrixWorld.elements,t=o.target?.matrixWorld.elements,s=o.castShadow?o.shadow:null,c=s?.camera
    return {id:o.id,type:o.isHemisphereLight?'hemisphere':o.isDirectionalLight?'directional':o.isSpotLight?'spot':o.isPointLight?'point':'ambient',
      color:o.color.toArray(),ground:o.groundColor?.toArray()??[0,0,0],intensity:o.intensity,position:[p[12],p[13],p[14]],
      target:t?[t[12],t[13],t[14]]:[0,0,0],distance:o.distance??0,decay:o.decay??0,angle:o.angle??0,penumbra:o.penumbra??0,
      shadow:s?{size:[s.mapSize.x,s.mapSize.y],bias:s.bias,normalBias:s.normalBias,radius:s.radius,
        camera:c.isOrthographicCamera?{left:c.left,right:c.right,top:c.top,bottom:c.bottom,near:c.near,far:c.far}:
          {fov:2*o.angle*180/Math.PI*(s.focus??1),aspect:s.mapSize.x/s.mapSize.y*(s.aspect??1),near:c.near,far:o.distance||c.far}}:null}
  }
  pass(scene,camera){
    const r=this.renderer,target=r.target
    if(scene.matrixWorldAutoUpdate)scene.updateMatrixWorld()
    if(camera.parent===null&&camera.matrixWorldAutoUpdate)camera.updateMatrixWorld()
    this.skipped=r.skip?.()??this.skipped
    const name=target===null?'main':target.isWebGLCubeRenderTarget?'probe':camera.layers.mask===1<<6?'mirror':camera.parent?'cctv':'target'
    const p={name,scene,lights:[],list:[],target:target?{id:this.target(target),face:r.face,
      viewport:target.viewport.toArray(),scissor:target.scissorTest?target.scissor.toArray():null}:null}
    this.project(scene,camera,0,p)
    const b=scene.background,shadow=r.shadowMap
    p.clear=true
    p.camera={world:camera.matrixWorld.elements.slice(),view:camera.matrixWorldInverse.elements.slice(),projection:camera.projectionMatrix.elements.slice(),
      fov:camera.fov,aspect:camera.aspect,near:camera.near,far:camera.far,layers:camera.layers.mask}
    p.background=!b?null:b.isColor?{color:b.toArray()}:{texture:this.texture(b)}
    p.backgroundIntensity=scene.backgroundIntensity;p.backgroundBlurriness=scene.backgroundBlurriness
    p.backgroundRotation=scene.backgroundRotation.toArray().slice(0,3)
    p.environment=this.probe(scene.environment)
    p.environmentIntensity=scene.environmentIntensity
    p.environmentRotation=scene.environmentRotation.toArray().slice(0,3)
    p.fog=scene.fog?{color:scene.fog.color.toArray(),density:scene.fog.density}:null
    p.shadows=shadow.enabled&&(shadow.autoUpdate||shadow.needsUpdate)
    shadow.needsUpdate=false
    // 같은 자리에 다시 그린 패스는 마지막 것만 남긴다. CCTV는 화면 네 칸이 서로 다른 자리다.
    const spot=q=>q.name+JSON.stringify(q.target)
    this.passes=this.passes.filter(q=>spot(q)!==spot(p))
    this.passes.push(p);this.scene=scene
  }
  /** 지금까지의 변경을 바이트로 만든다. roots에 든 나무에서 빠진 물체는 지운다. */
  take(){
    const inTree=o=>{while(o.parent)o=o.parent;return o===this.scene}
    for(const [o,group] of this.shown){
      if(!inTree(o))continue
      const e=this.object(o,group)
      this.geometry(o.geometry)
      if(o.isInstancedMesh)this.instances(o)
      for(const [m] of e.parts)if(m.visible)this.live.add(m)
      if(o.customDepthMaterial)this.live.add(o.customDepthMaterial)
    }
    this.shown.clear()
    for(const m of this.live)this.material(m)
    this.live.clear()
    const references=new Set()
    for(const [o,e] of this.objects){
      if(!inTree(o)){
        this.objects.delete(o)
        if(e.sent)for(const id of e.ids)this.gone.draw.push(id)
        for(const id of e.ids)this.moved.delete(id)
        if(this.sent.instances.delete(o.id)){
          this.gone.instances.push(o.id)
          this.out.instances=this.out.instances.filter(r=>r.id!==o.id)
        }
        e.dead=true
        continue
      }
      references.add(o.geometry.id)
      for(const [m] of e.parts)if(this.sent.material.has(m.id))this.touch(m)
      if(o.customDepthMaterial)this.touch(o.customDepthMaterial)
      if(e.dirty){
        e.dirty=false;e.sent=true
        const kind=o.isPoints?'points':o.isSprite?'sprite':o.isLineSegments?'segments':o.isLineLoop?'loop':o.isLine?'line':'mesh'
        e.parts.forEach(([m,range],i)=>this.out.draw.push({id:e.ids[i],object:o.id,name:o.name||o.parent?.name||'',kind,geometry:o.geometry.id,material:m.id,
          instances:o.isInstancedMesh?o.id:null,range,world:Array.from(e.world),group:e.group,order:o.renderOrder,layers:o.layers.mask,
          cast:o.castShadow,receive:o.receiveShadow,culled:o.frustumCulled,
          morph:o.morphTargetInfluences&&!o.isInstancedMesh?[...o.morphTargetInfluences]:null,depth:o.customDepthMaterial?.id??null}))
        for(const id of e.ids)this.moved.delete(id)
      }
    }
    for(const id of this.sent.geometry.keys())if(!references.has(id)){
      this.drop('geometry',id)
      this.out.geometry=this.out.geometry.filter(r=>r.id!==id)
    }
    for(const kind of ['material','texture','image'])for(const [id,e] of this.sent[kind])if(e.seen<this.seq-keepDead){
      this.drop(kind,id)
    }
    this.out.pass=this.passes.map(({scene,list,...p})=>{
      const ids=[]
      for(const o of list){
        const e=this.objects.get(o)
        if(e)for(let i=0;i<e.parts.length;i++)if(e.parts[i][0].visible)ids.push(e.ids[i])
      }
      const key=p.name+(p.target?.face??'')+(p.target?.id??''),old=this.lists.get(key)
      const same=old&&old.length===ids.length&&ids.every((v,i)=>v===old[i])
      this.lists.set(key,ids)
      return {...p,draws:same?null:this.array(Uint32Array.from(ids),1)}
    })
    let moves=null
    if(this.moved.size){
      const ids=Uint32Array.from(this.moved.keys()),world=new Float64Array(ids.length*16)
      let i=0;for(const e of this.moved.values())world.set(e.world,16*i++)
      moves={ids:this.array(ids,1),world:this.array(world,16)}
    }
    // 같은 묶음에서 다시 만들어진 id는 지우지 않는다.
    for(const kind of kinds){
      const fresh=new Set(this.out[kind].map(r=>r.id))
      this.gone[kind]=this.gone[kind].filter(id=>!fresh.has(id)||!this.sent[kind]?.has(id)&&kind!=='draw')
    }
    const full=this.seq===0
    const json={version:1,full,seq:this.seq,frame:this.frame,state:this.state,native:this.native,chunks:full?T.ShaderChunk:null,library:full?library():null,...this.out,moves,removed:this.gone}
    const head=new Uint8Array(globalThis.native?.utf8?globalThis.native.utf8(JSON.stringify(json)):new TextEncoder().encode(JSON.stringify(json)))
    const start=16+head.length+15&~15,bytes=new Uint8Array(start+this.length),view=new DataView(bytes.buffer)
    bytes.set([0x53,0x43,0x4e,0x31]);view.setUint32(4,head.length,true);view.setUint32(8,this.length,true)
    bytes.set(head,16);bytes.fill(32,16+head.length,start)
    for(const [at,a] of this.chunks)bytes.set(new Uint8Array(a.buffer,a.byteOffset,a.byteLength),start+at)
    this.seq++;this.passes=[]
    this.clearOut()
    return bytes.buffer
  }
  touch(m){
    const e=this.sent.material.get(m.id)
    if(!e)return
    e.seen=this.seq
    const keep=t=>{
      const x=this.sent.texture.get(t.id)
      if(!x)return
      x.seen=this.seq
      const i=this.sent.image.get(t.isRenderTargetTexture?this.images.get(t):this.images.get(t.source.data))
      if(i)i.seen=this.seq
    }
    for(const name of mapNames)if(m[name]?.isTexture)keep(m[name])
    const u=this.compiled.get(m)?.uniforms
    for(const name in u)if(u[name].value?.isTexture)keep(u[name].value)
  }
}

// 고치지 않은 재질과 배경이 쓰는 원문.
function library(){
  const names={...shaderOf,background:'background',backgroundCube:'backgroundCube',cube:'cube',equirect:'equirect'}
  return Object.fromEntries(Object.entries(names).map(([k,v])=>[k,{vertex:T.ShaderLib[v].vertexShader,fragment:T.ShaderLib[v].fragmentShader}]))
}

/** 관문에서 두 실행 환경의 결과를 견주는 합계. 실험 때의 식과 같다. */
export function tally(scene){
  let meshes=0,instances=0,sum=0
  scene.traverseVisible(o=>{
    if(!o.isMesh)return
    meshes++
    const a=o.isInstancedMesh?o.instanceMatrix.array:o.geometry.attributes.position.array,n=o.isInstancedMesh?97:89
    if(o.isInstancedMesh)instances+=o.count
    for(let i=0;i<a.length;i++)sum+=a[i]*(i%n+1)
  })
  return {meshes,instances,checksum:+sum.toFixed(1)}
}
