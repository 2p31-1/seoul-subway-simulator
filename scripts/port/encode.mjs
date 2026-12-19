// 비교할 값을 이진으로 적는다. Rust 쪽 읽기는 port/oracle.rs에 있다.
// three.js 객체는 이식 크레이트의 형(Geometry, Draw, Instance)에 해당하는 내용으로 바꾼다.
import * as T from 'three'
const arrays=new Map([[Float32Array,5],[Float64Array,6],[Uint32Array,7],[Int32Array,8],[Uint16Array,9],[Int16Array,10],[Uint8Array,11],
  [Uint8ClampedArray,11],[Int8Array,12]])

export function encode(value){
  // 값마다 배열을 따로 만들면 큰 사례가 Node의 기본 메모리를 넘는다. 커지는 버퍼 하나에 이어 적는다.
  let out=Buffer.allocUnsafe(1<<20),end=0
  const room=n=>{
    if(end+n>out.length){const wider=Buffer.allocUnsafe(Math.max(out.length*2,end+n));out.copy(wider,0,0,end);out=wider}
    end+=n
    return end-n
  }
  const byte=n=>{const at=room(1);out[at]=n},u32=n=>{const at=room(4);out.writeUInt32LE(n,at)}
  const text=s=>{const n=Buffer.byteLength(s);u32(n);const at=room(n);out.write(s,at)}
  const walk=v=>{
    if(v===null||v===undefined)return byte(0)
    if(typeof v==='boolean')return byte(v?2:1)
    if(typeof v==='number'){byte(3);const at=room(8);return void out.writeDoubleLE(v,at)}
    if(typeof v==='string'){byte(4);return text(v)}
    const tag=arrays.get(v.constructor)
    if(tag){byte(tag);u32(v.length);const at=room(v.byteLength);return void out.set(new Uint8Array(v.buffer,v.byteOffset,v.byteLength),at)}
    const plain=describe(v)
    if(Array.isArray(plain)){byte(13);u32(plain.length);return plain.forEach(walk)}
    const entries=Object.entries(plain).filter(e=>typeof e[1]!=='function'&&e[1]!==undefined)
    byte(14);u32(entries.length)
    for(const [k,x] of entries){text(k);walk(x)}
  }
  walk(value)
  return out.subarray(0,end)
}

function describe(v){
  if(v instanceof Map)return Object.fromEntries(v)
  if(v instanceof Set)return [...v]
  if(v.isVector2)return [v.x,v.y]
  if(v.isVector3)return [v.x,v.y,v.z]
  if(v.isVector4||v.isQuaternion)return [v.x,v.y,v.z,v.w]
  if(v.isColor)return [v.r,v.g,v.b]
  if(v.isEuler)return [v.x,v.y,v.z]
  if(v.isMatrix3||v.isMatrix4)return [...v.elements]
  if(v.isSphere)return [v.center.x,v.center.y,v.center.z,v.radius]
  if(v.isBox3)return [...v.min,...v.max]
  if(v.isBufferGeometry)return geometry(v)
  if(v.isObject3D)return draws(v)
  if(v.isMaterial)return material(v)
  return v
}

const flat=a=>{
  if(!a)return null
  if(!a.isInterleavedBufferAttribute)return a.array
  const {array,stride}=a.data,out=new array.constructor(a.count*a.itemSize)
  for(let i=0;i<a.count;i++)for(let j=0;j<a.itemSize;j++)out[i*a.itemSize+j]=array[i*stride+a.offset+j]
  return out
}
export function geometry(g){
  const {position,normal,uv,color,...rest}=g.attributes
  return {position:flat(position),normal:flat(normal),uv:flat(uv),color:flat(color),
    index:g.index?Uint32Array.from(g.index.array):new Uint32Array(0),
    groups:g.groups.map(q=>[q.start,q.count,q.materialIndex]),
    morphs:(g.morphAttributes.position??[]).map(flat),
    extra:Object.fromEntries(Object.entries(rest).filter(([,a])=>!a.isInstancedBufferAttribute).map(([k,a])=>[k,flat(a)]))}
}

const sides=['front','back','double']
/** 나무를 그리기 목록으로 편다. 순서는 장면을 그릴 때의 순회 순서다. */
export function draws(root){
  root.updateMatrixWorld(true)
  const out=[]
  const visit=(o,visible,range)=>{
    visible&&=o.visible
    // 개수가 0인 InstancedMesh는 아무것도 그리지 않는다. Rust는 이런 그리기를 만들지 않는다.
    if((o.isMesh||o.isPoints||o.isLine)&&!(o.isInstancedMesh&&!o.count)){
      const list=Array.isArray(o.material)?o.geometry.groups.map((g,i)=>[o.material[g.materialIndex],i]):[[o.material,null]]
      for(const [m,group] of list)out.push({geometry:geometry(o.geometry),material:m.name,vertexColors:m.vertexColors,look:look(m),instances:o.isInstancedMesh?instances(o):null,
        sphere:o.isInstancedMesh?(o.boundingSphere??(o.computeBoundingSphere(),o.boundingSphere)):null,group,world:o.matrixWorld,
        cast:o.castShadow,receive:o.receiveShadow,culled:o.frustumCulled,order:o.renderOrder,depth:!!o.customDepthMaterial,layers:o.layers.mask,visible,range})
    }
    if(o.isLOD){
      const c=new T.Vector3().setFromMatrixPosition(o.matrixWorld)
      o.levels.forEach((l,i)=>visit(l.object,visible,[c.x,c.y,c.z,l.distance,o.levels[i+1]?.distance??Infinity,o.levels[i+1]?.hysteresis??l.hysteresis]))
      for(const c of o.children)if(!o.levels.some(l=>l.object===c))visit(c,visible,range)
    }else for(const c of o.children)visit(c,visible,range)
  }
  visit(root,true,null)
  return out
}
/** 재질 값. 화소는 양이 많아 지문만 싣는다. */
const sums=new WeakMap()
function look(m){
  const {color,emissive,normalScale,...out}=material(m)
  // 다른 문맥으로 옮겨도 남도록 three.js의 값을 배열로 푼다.
  for(const [k,v] of Object.entries({color,emissive,normalScale}))if(v)out[k]=describe(v)
  // 이름을 붙이지 않은 셰이더 수정은 함수 본문이 키다. Rust는 재질의 이름을 쓴다.
  if(out.program?.includes('=>'))out.program=m.name
  for(const k of maps)if(out[k]){
    const bytes=out[k].image
    if(ArrayBuffer.isView(bytes)&&!sums.has(bytes))sums.set(bytes,hash(bytes))
    out[k]={...out[k],image:sums.get(bytes)??bytes,matrix:[...out[k].matrix.elements]}
  }
  return out
}
const hash=bytes=>{let a=0x811c9dc5;for(const b of bytes)a=Math.imul(a^b,0x01000193)>>>0;return a}
/** Instance와 같은 15개 수: 행렬의 네 열에서 위 세 행, 그리고 색. */
function instances(o){
  const m=o.instanceMatrix.array,c=o.instanceColor?.array,out=new Float32Array(o.count*15)
  for(let i=0;i<o.count;i++){
    for(let k=0;k<4;k++)for(let r=0;r<3;r++)out[i*15+k*3+r]=m[i*16+k*4+r]
    for(let r=0;r<3;r++)out[i*15+12+r]=c?c[i*3+r]:1
  }
  return out
}

const maps=['map','normalMap','roughnessMap','metalnessMap','emissiveMap','alphaMap','aoMap','bumpMap']
const plainCompile=T.Material.prototype.onBeforeCompile
/** 재질 값. 셰이더는 이름으로만 비교한다. */
export function material(m){
  const own=m.isShaderMaterial
  const program=own?m.name:m.onBeforeCompile!==plainCompile?m.customProgramCacheKey():null
  const out={name:m.name,type:m.type,color:m.color,emissive:m.emissive,emissiveIntensity:m.emissiveIntensity,roughness:m.roughness,metalness:m.metalness,
    opacity:m.opacity,transparent:m.transparent,alphaTest:m.alphaTest,side:sides[m.side],forceSinglePass:m.forceSinglePass,
    blending:m.blending,depthWrite:m.depthWrite,depthTest:m.depthTest,colorWrite:m.colorWrite,vertexColors:m.vertexColors,fog:own?m.fog:m.fog??null,
    toneMapped:m.toneMapped,polygonOffset:m.polygonOffset?[m.polygonOffsetFactor,m.polygonOffsetUnits]:null,normalScale:m.normalScale,bumpScale:m.bumpScale,
    aoMapIntensity:m.aoMapIntensity,envMapIntensity:m.envMapIntensity,program}
  for(const k of maps)if(m[k])out[k]=texture(m[k])
  return out
}
export function texture(t){
  const d=t.source.data
  return {image:d?.getContext?'canvas':d?.path??(d?.data?d.data:null),srgb:t.colorSpace===T.SRGBColorSpace,
    wrap:[t.wrapS,t.wrapT],mag:t.magFilter,min:t.minFilter,anisotropy:t.anisotropy,flipY:t.flipY,mipmaps:t.generateMipmaps,
    matrix:(t.matrixAutoUpdate&&t.updateMatrix(),t.matrix)}
}
