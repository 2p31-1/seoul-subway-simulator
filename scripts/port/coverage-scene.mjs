// 장면을 그리기 단위의 목록으로 풀고, 웹과 Rust의 목록을 웹 모듈별로 비교한다.
import crypto from 'node:crypto'
import {isDeepStrictEqual} from 'node:util'

const arrays={f32:Float32Array,f64:Float64Array,u32:Uint32Array,i32:Int32Array,u16:Uint16Array,i16:Int16Array,u8:Uint8Array,i8:Int8Array}
export const sha=(...parts)=>{const h=crypto.createHash('sha1');for(const p of parts)h.update(typeof p==='string'?p:Buffer.from(p.buffer,p.byteOffset,p.byteLength));return h.digest('hex').slice(0,16)}
export function unpack(bytes){
  const magic=bytes.toString('latin1',0,4),n=bytes.readUInt32LE(4),json=JSON.parse(bytes.toString('utf8',16,16+n))
  const start=16+n+15&~15
  // 배열은 16바이트 경계에 있지만 Buffer 자체의 시작은 아닐 수 있다.
  const blob=bytes.buffer.slice(bytes.byteOffset+start,bytes.byteOffset+bytes.length)
  const view=r=>r&&new arrays[r.type](blob,r.at,r.bytes/arrays[r.type].BYTES_PER_ELEMENT)
  return {magic,json,view}
}
// 웹은 작은 도형의 인덱스를 u16으로, Rust는 늘 u32로 적는다. 자료형이 아니라 값을 비교한다.
const wide=index=>index&&Uint32Array.from(index)
const identity=JSON.stringify([1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1])

/** 웹 장면 묶음(.scn) → 그리기 목록. trace가 있으면 정점과 인스턴스 구간의 출처를 붙인다. */
export function webDraws(bytes,trace){
  const {json,view}=unpack(bytes),by=k=>new Map(json[k].map(r=>[r.id,r]))
  const geometry=by('geometry'),instances=by('instances'),materials=by('material')
  const textures=by('texture'),images=by('image'),programs=by('program'),cache=new Map(),hidden={type:'hidden',name:'(숨김)'}
  const from=(kind,id)=>trace?.[kind].get(id)??'?'
  // id는 실행마다 다르므로 가리키는 내용으로 바꾼다.
  const image=id=>{
    const i=images.get(id);if(!i)return null
    const {id:_,version,pixels,ops,reset,...rest}=i
    // 경로와 그라디언트의 번호는 장면 전체에서 매긴 것이라, 이 그림에 나온 순서로 다시 매긴다.
    const serials=new Map(),serial=(kind,n)=>{const k=kind+n;if(!serials.has(k))serials.set(k,serials.size);return serials.get(k)}
    const deep=v=>Array.isArray(v)?typeof v[0]==='string'&&v[0][0]==='#'?[v[0],serial({'#stop':'gradient','#matrix':'pattern'}[v[0]]??v[0].slice(1),v[1]),...v.slice(2).map(deep)]:v.map(deep):v&&typeof v==='object'?v.type&&v.at!==undefined?sha(view(v)):
      v.canvas?{canvas:image(v.canvas)}:v.image?{image:image(v.image)}:
      Number.isInteger(v.path)?{path:serial('path',v.path)}:Number.isInteger(v.gradient)?{gradient:serial('gradient',v.gradient)}:Number.isInteger(v.pattern)?{pattern:serial('pattern',v.pattern)}:Object.fromEntries(Object.entries(v).map(([k,x])=>[k,deep(x)])):v
    return {...rest,...ops&&{ops:sha(JSON.stringify(deep(ops)))},...pixels&&{pixels:sha(view(pixels))}}
  }
  const texture=id=>{
    const key='t'+id;if(cache.has(key))return cache.get(key)
    const t=textures.get(id);let out=null
    if(t){const {id:_,version,image:i,...rest}=t;out={...rest,image:image(i)}}
    cache.set(key,out);return out
  }
  const material=id=>{
    // visible=false인 재질은 그려지지 않으므로 묶음에 없다.
    if(!materials.has(id))return hidden
    if(cache.has(id))return cache.get(id)
    const {id:_,version,program,maps,uniforms,...rest}=materials.get(id),p=programs.get(program)
    const value=v=>Array.isArray(v)?v.map(value):v&&typeof v==='object'&&'texture' in v?texture(v.texture):v
    const out={...rest,program:p?sha(p.vertex,'\0',p.fragment):null,maps:Object.fromEntries(Object.entries(maps).map(([k,v])=>[k,texture(v)])),
      uniforms:Object.fromEntries(Object.entries(uniforms).map(([k,v])=>[k,value(v)]))}
    cache.set(id,out);return out
  }
  const shape=id=>{
    const key='g'+id;if(cache.has(key))return cache.get(key)
    const g=geometry.get(id),attributes=Object.fromEntries(Object.entries(g.attributes).filter(([,r])=>!r.instanced).map(([k,r])=>[k,{size:r.size,data:view(r)}]))
    const print=(attributes,index)=>({attributes,index,hash:sha(...Object.entries(attributes).sort().flatMap(([k,a])=>[k,a.data]),index??'')})
    // 그리는 구간(drawRange) 밖의 인덱스는 다음에 쓸 빈자리다.
    const [from,many]=g.range??[0,null];let index=wide(view(g.index)),top=0
    if(index&&many!==null){index=index.slice(from,from+many);for(const v of index)top=Math.max(top,v+1)}
    const out=print(attributes,index)
    // 정점도 구간만큼만 쓴 도형은 compare가 Rust의 정점 수를 보고 이것으로 바꾼다.
    if(top)out.used=print(Object.fromEntries(Object.entries(attributes).map(([k,a])=>[k,{...a,data:a.data.slice(0,top*a.size)}])),index)
    cache.set(key,out);return out
  }
  // 준비용으로 잠깐 만들었다 지운 물체는 목록에 남아 있어도 화면에 나오지 않는다.
  const gone=new Set(json.removed.draw)
  // 묶음에는 CCTV처럼 앞서 그린 패스의 물체도 남는다. 본 화면에 없고 다른 패스에만 나오는 것은 뺀다.
  // 거리 때문에 어느 패스에도 없는 물체(LOD)는 양쪽에 다 있으므로 남긴다.
  const ids=p=>p.draws?[...view(p.draws)]:[],passes=json.pass??[],main=new Set(passes.at(-1)?ids(passes.at(-1)):[])
  if(main.size)for(const p of passes)for(const id of ids(p))if(!main.has(id))gone.add(id)
  const out=json.draw.filter(d=>!gone.has(d.id)).map(d=>{
    const i=d.instances&&instances.get(d.instances),n=i?.count??0
    const matrix=i&&view(i.matrix),color=i?.color&&view(i.color),rows=i&&new Float32Array(n*15)
    for(let k=0;k<n;k++){
      for(let c=0;c<4;c++)for(let r=0;r<3;r++)rows[k*15+c*3+r]=matrix[k*16+c*4+r]
      for(let c=0;c<3;c++)rows[k*15+12+c]=color?color[k*3+c]:1
    }
    const m=material(d.material)
    return {shape:shape(d.geometry),instances:rows,material:m,key:m.name||m.key||m.type,world:d.world,order:d.order,layers:d.layers,
      cast:d.cast,receive:d.receive,culled:d.culled,kind:d.kind,range:d.range,
      owner:from('object',d.object),geometryOwner:from('geometry',d.geometry),materialOwner:from('material',d.material),
      visible:materials.has(d.material),shown:!main.size||main.has(d.id),spans:trace?.spans.get(d.geometry),parts:trace?.parts.get(d.object)}
  })
  // Rust 물체의 표시 거리를 잴 카메라. 부품만 만든 묶음에는 본 화면이 없다.
  if(main.size)out.eye=passes.at(-1).camera?.world?.slice(12,15)
  return out
}
/** Rust 시험이 Model::draws를 적은 파일 → 같은 그리기 목록. 형식은 docs/metal-parity/port-progress.md. */
export function nativeDraws(bytes){
  const {magic,json,view}=unpack(bytes)
  if(magic!=='PMD1')throw Error('PMD1 형식이 아님: '+magic)
  return {input:json.input,module:json.module,draws:json.draws.map(d=>{
    const attributes=Object.fromEntries(Object.entries(d.shape.attributes).map(([k,r])=>[k,{size:r.size,data:view(r)}])),index=wide(view(d.shape.index))
    return {...d,shape:{attributes,index,hash:sha(...Object.entries(attributes).sort().flatMap(([k,a])=>[k,a.data]),index??'')},
      instances:view(d.instances),key:d.material?.name||d.material?.key||'',world:d.world??JSON.parse(identity),owner:json.module}
  })}
}

const ordered=new DataView(new ArrayBuffer(8))
const rank=v=>{ordered.setFloat32(0,v);const i=ordered.getInt32(0);return i<0?-2147483648-i:i}
export const ulps=(a,b)=>Object.is(a,b)?0:a===b?0:Math.abs(rank(a)-rank(b))
const spansOf=(list,count,fallback)=>(list?.length?list:[[0,fallback]]).map(([at,owner],i,all)=>[at,all[i+1]?.[0]??count,owner]).filter(s=>s[1]>s[0])

/** 그리기 하나를 모듈별 몫으로 나눈다. 같은 모듈의 구간이 떨어져 있으면 순서대로 이어 붙인다. */
export function shares(draw){
  const out=[]
  if(draw.instances){
    const n=draw.instances.length/15
    for(const [a,z,owner] of spansOf(draw.parts,n,draw.owner))out.push({owner,kind:'instances',a,z})
  }else{
    const n=draw.shape.attributes.position?.data.length/3||0
    for(const [a,z,owner] of spansOf(draw.spans,n,draw.geometryOwner==='?'?draw.owner:draw.geometryOwner))out.push({owner,kind:'vertices',a,z})
  }
  return out
}

/** 여러 모듈이 섞인 웹 그리기에서 한 모듈의 몫만 떼어 낸다. 모듈 하나만 실행한 Rust 출력과 비교할 때 쓴다. */
export function slice(draws,owner){
  const out=[];out.eye=draws.eye
  for(const d of draws){
    const all=shares(d),own=all.filter(s=>s.owner===owner)
    if(!own.length)continue
    if(own.length===all.length){out.push({...d,owner,spans:undefined,parts:undefined,geometryOwner:owner});continue}
    const cut=(data,size)=>{
      const r=new data.constructor(own.reduce((n,s)=>n+(s.z-s.a)*size,0));let at=0
      for(const s of own){r.set(data.subarray(s.a*size,s.z*size),at);at+=(s.z-s.a)*size}
      return r
    }
    const next={...d,owner,spans:undefined,parts:undefined,geometryOwner:owner}
    if(d.instances)next.instances=cut(d.instances,15)
    else{
      const attributes=Object.fromEntries(Object.entries(d.shape.attributes).map(([k,a])=>[k,{size:a.size,data:cut(a.data,a.size)}]))
      let index=null
      if(d.shape.index){
        const map=new Map();let n=0
        for(const s of own)for(let v=s.a;v<s.z;v++)map.set(v,n++)
        index=Uint32Array.from([...d.shape.index].filter(v=>map.has(v)).map(v=>map.get(v)))
      }
      next.shape={attributes,index,hash:sha(...Object.entries(attributes).sort().flatMap(([k,a])=>[k,a.data]),index??'')}
    }
    out.push(next)
  }
  return out
}
/** 그리기 목록 → PMD1 바이트 */
export function packNative(draws,input,module){
  const chunks=[];let length=0
  const ref=(data,size)=>{
    if(!data)return null
    const at=length,type=Object.keys(arrays).find(k=>arrays[k]===data.constructor)
    chunks.push(Buffer.from(data.buffer,data.byteOffset,data.byteLength),Buffer.alloc((data.byteLength+15&~15)-data.byteLength));length+=data.byteLength+15&~15
    return {at,bytes:data.byteLength,type,size,count:data.length/size}
  }
  const json=Buffer.from(JSON.stringify({input,module,draws:draws.map(({shape,instances,material,key,owner,geometryOwner,materialOwner,spans,parts,range,...d})=>({...d,
    shape:{attributes:Object.fromEntries(Object.entries(shape.attributes).map(([k,a])=>[k,ref(a.data,a.size)])),index:ref(shape.index,1)},
    instances:ref(instances,15),material:{...material,name:key}}))}))
  const head=Buffer.alloc(16);head.write('PMD1','latin1');head.writeUInt32LE(json.length,4);head.writeUInt32LE(length,8)
  return Buffer.concat([head,json,Buffer.alloc((json.length+15&~15)-json.length,' '),...chunks])
}

/** 웹 장면 전체의 모듈별 개수와 지문. 지문이 같으면 그 모듈의 출력은 비트까지 같다. */
export function digest(draws){
  const modules={},hashes={},seen=new Set()
  const at=o=>modules[o]??={draws:0,vertices:0,triangles:0,instances:0,materials:0}
  const add=(o,...parts)=>{const h=hashes[o]??=crypto.createHash('sha1');for(const p of parts)h.update(typeof p==='string'?p:Buffer.from(p.buffer,p.byteOffset,p.byteLength))}
  const note=(d,s)=>{
    const m=at(s.owner);m[s.kind]+=s.z-s.a
    if(s.kind==='instances'){add(s.owner,d.key,d.shape.hash,d.instances.subarray(s.a*15,s.z*15));return}
    add(s.owner,d.key)
    for(const [k,a] of Object.entries(d.shape.attributes).sort())add(s.owner,k,a.data.subarray(s.a*a.size,s.z*a.size))
  }
  for(const d of draws){
    at(d.owner).draws++
    for(const s of shares(d))note(d,s)
    if(!d.instances&&d.shape.index){
      const ix=d.shape.index,list=shares(d);let j=0
      const local=new Map()
      for(let i=0;i<ix.length;i+=3){
        const v=ix[i];if(!(v>=list[j]?.a&&v<list[j]?.z))j=list.findIndex(s=>v>=s.a&&v<s.z)
        if(j<0)throw Error('구간 밖의 인덱스 '+v)
        const s=list[j];at(s.owner).triangles++
        let l=local.get(s);if(!l)local.set(s,l=[])
        l.push(ix[i]-s.a,ix[i+1]-s.a,ix[i+2]-s.a)
      }
      for(const [s,l] of local)add(s.owner,Int32Array.from(l))
    }
    if(!seen.has(d.material)){seen.add(d.material);at(d.materialOwner).materials++;add(d.materialOwner,JSON.stringify(d.material))}
    add(d.owner,JSON.stringify([d.world,d.order,d.layers,d.cast,d.receive,d.culled,d.range]))
  }
  for(const o in modules)modules[o].hash=hashes[o]?.digest('hex').slice(0,16)??''
  return Object.fromEntries(Object.entries(modules).sort(([a],[b])=>a<b?-1:1))
}

// 참거짓을 수로 넘기는 셰이더 변수가 있고, JSON의 -0과 0은 같은 값으로 본다.
const same=(a,b)=>{
  if(typeof a==='boolean'&&typeof b==='number')a=+a
  if(Array.isArray(a)&&Array.isArray(b))return a.length===b.length&&a.every((v,i)=>same(v,b[i]))
  return a===b||a==null&&b==null||a!==a&&b!==b
}
/** 재질 값의 차이. 값이 적힌 항목만 본다. 이름 없는 웹 재질은 이름을 비교하지 않는다. */
export function materialDifferences(web,native){
  const out=[],say=(k,a,b)=>out.push(`재질 ${k}: 웹 ${JSON.stringify(a)?.slice(0,80)} Rust ${JSON.stringify(b)?.slice(0,80)}`)
  for(const [k,v] of Object.entries(native)){
    if(k==='key'||k==='name'||!(k in web))continue
    if(k==='maps'){
      const list=m=>Object.keys(m).sort().join(' ')
      if(list(web.maps)!==list(v)){say('그림',list(web.maps),list(v));continue}
      for(const [m,t] of Object.entries(v))for(const f in t)if(web.maps[m]&&f in web.maps[m]&&!same(web.maps[m][f],t[f]))say(m+' '+f,web.maps[m][f],t[f])
    }else if(k==='uniforms'){
      for(const [u,x] of Object.entries(v))if(u in web.uniforms&&!same(web.uniforms[u],x))say('변수 '+u,web.uniforms[u],x)
    }else if(!same(web[k],v))say(k,web[k],v)
  }
  return out
}
/** 웹과 Rust의 그리기 목록을 짝지어 모듈별로 집계한다. only를 주면 그 모듈의 몫만 본다.
 * exact는 비트 동일, near는 f32 끝자리 limit개 이내, off는 그보다 큰 차이, missing은 짝이 없음.
 * unseen은 짝이 없지만 본 화면에도 나오지 않는 것(표시 거리 밖이거나 숨긴 물체)이며 차이로 세지 않는다. */
export function compare(web,native,{only,limit=1}={}){
  const result={},at=o=>result[o]??={exact:0,near:0,off:0,missing:0,extra:0,flags:0,unseen:0,worst:0,first:null}
  const size=d=>d.instances?d.instances.length/15:d.shape.attributes.position?.data.length/3||0
  // 열차마다 붙는 재질 이름의 구분은 웹에 없다.
  for(const d of native)d.key=d.key.replace(/^(Rolling stock) \w+ \//,'$1 /')
  // 도로 표지의 색에는 시트에서 받은 자리가 들어 있다. 칸을 비우고 채운 차례에 따라 달라지며 그림에는 나타나지 않는다.
  const unplaced=d=>{
    if(d.key!=='Street signage'||!d.instances)return d
    const instances=d.instances.slice();for(let i=12;i<instances.length;i+=15)instances[i]=instances[i+1]=0
    return {...d,instances}
  }
  web=Object.assign(web.map(unplaced),{eye:web.eye});native=native.map(unplaced)
  const corners=s=>s.attributes.position?.data.length/3||0,kept=new Set(native.map(n=>n.key+'|'+corners(n.shape)))
  const wanted=web.filter(d=>!only||shares(d).some(s=>only.has(s.owner))).map(d=>{
    const used=d.shape.used
    return used&&!kept.has(d.key+'|'+corners(d.shape))&&kept.has(d.key+'|'+corners(used))?{...d,shape:used}:d
  }),free=new Set(native)
  const eye=web.eye,seen=n=>{
    if(n.visible===false)return false
    if(!eye||!n.range)return true
    const far=Math.hypot(...n.range.center.map((v,i)=>v-eye[i]))
    // far에 가까운 곳에서는 앞서 보이고 있었는지에 따라 달라진다. 어느 쪽인지 알 수 없으므로 빠져 있어도 된다.
    return far>=n.range.near&&far<(n.range.far??Infinity)*(1-(n.range.hysteresis??0))
  }
  // 내용까지 같은 것부터 짝짓는다. 칸마다 같은 도형을 같은 수만큼 두는 일이 많아 개수만으로는 다른 칸과 짝지어진다.
  // 남은 것은 조건을 줄여 짝짓는다. 첫 인스턴스의 위치가 같으면 같은 칸으로 본다.
  const rows=new Map(),content=d=>{let h=rows.get(d);if(!h)rows.set(d,h=d.instances?sha(d.instances):'');return h}
  const first=d=>d.instances?[...d.instances.subarray(9,12)].join():d.world.slice(12,15).map(Math.fround).join()
  const keys=[d=>[d.key,d.shape.hash,content(d),first(d),d.cast,d.receive,d.layers],d=>[d.key,d.shape.hash,content(d)],
    d=>[d.key,!!d.instances,d.shape.hash,size(d),first(d)],d=>[d.key,!!d.instances,d.shape.hash,first(d)],
    d=>[d.key,!!d.instances,d.shape.hash,size(d)],d=>[d.key,!!d.instances,d.instances?d.shape.hash:'',size(d)],
    d=>[d.key,!!d.instances,d.instances?d.shape.hash:''],d=>[!!d.instances,d.shape.hash,size(d)],
    // 이름 없는 셰이더는 웹이 쓰지 않는 속성을 빼기도 하므로 위치만 본다.
    d=>[!!d.instances,sha(d.shape.attributes.position?.data??''),size(d)],d=>[d.key,!!d.instances,size(d)],d=>[d.key,!!d.instances]]
  const settle=(d,n)=>{
    const at=new Map(),list=n.instances.slice(),used=new Set(),row=(a,i)=>a.subarray(i*15,i*15+15),name=r=>[...r].map(v=>v+0).join()
    for(let i=0;i<size(n);i++){const k=name(row(n.instances,i));at.has(k)?at.get(k).push(i):at.set(k,[i])}
    const left=[]
    for(let i=0;i<size(d);i++){const j=at.get(name(row(d.instances,i)))?.shift();if(j===undefined)left.push(i);else{used.add(j);list.set(row(n.instances,j),i*15)}}
    let j=0;for(const i of left){while(used.has(j))j++;used.add(j);list.set(row(n.instances,j),i*15)}
    n.instances=list
  }
  const pair=new Map()
  for(const [n,key] of keys.entries()){
    const index=new Map(),loose=n===7||n===8
    // 이름을 보지 않는 짝짓기(7, 8번째)는 본 화면에 나오는 것끼리만 한다.
    for(const d of free){if(loose&&!seen(d))continue;const k=key(d).join('|');index.has(k)?index.get(k).push(d):index.set(k,[d])}
    for(const d of wanted)if(!pair.has(d)&&!(loose&&d.shown===false)){const n=index.get(key(d).join('|'))?.shift();if(n){pair.set(d,n);free.delete(n)}}
  }
  // 강물처럼 한쪽은 물체의 행렬로, 다른 쪽은 정점에 자리를 넣은 것. 세계 좌표의 정점이 같으면 같은 그림이다.
  const placed=d=>{
    const p=d.shape.attributes.position.data,m=d.world,o=new Float32Array(p.length)
    for(let i=0;i<p.length;i+=3)for(let k=0;k<3;k++)o[i+k]=m[k]*p[i]+m[4+k]*p[i+1]+m[8+k]*p[i+2]+m[12+k]+0
    return o
  }
  for(const d of wanted)if(!pair.has(d)&&!d.material.name&&!d.instances&&d.shape.attributes.position){
    const at=placed(d),n=[...free].find(n=>!n.instances&&size(n)===size(d)&&!placed(n).some((v,i)=>v!==at[i]))
    if(!n)continue
    const set=(x,p)=>({...x,world:JSON.parse(identity),shape:{...x.shape,attributes:{...x.shape.attributes,position:{size:3,data:p}}}})
    const same=set(d,at);free.delete(n);wanted[wanted.indexOf(d)]=same;pair.set(same,set(n,at))
  }
  const row=(o,a,b,from,to,label)=>{
    let worst=0,where=-1
    for(let i=from;i<to;i++){const u=ulps(a[i],b[i]);if(u>worst){worst=u;where=i}}
    if(worst>o.worst)o.worst=worst
    if(worst>limit&&!o.first)o.first=`${label}[${where}] 웹 ${a[where]} Rust ${b[where]}`
    return worst
  }
  for(const d of wanted){
    const n=pair.get(d)
    // 인스턴스의 순서만 다르면 그림은 같다. 불투명한 것은 순서를 맞춰 놓고 비교한다.
    if(n&&d.instances&&n.instances&&!d.material.transparent&&size(d)===size(n)&&content(d)!==content(n))settle(d,n)
    for(const s of shares(d)){
      if(only&&!only.has(s.owner))continue
      const o=at(s.owner)
      if(!n&&d.shown===false){o.unseen+=s.z-s.a;continue}
      if(!n){o.missing+=s.z-s.a;o.first??='짝이 없는 그리기: '+d.key;continue}
      for(let i=s.a;i<s.z;i++){
        let worst=0
        if(i>=size(n)){o.missing++;continue}
        if(s.kind==='instances')worst=row(o,d.instances,n.instances,i*15,i*15+15,d.key+' 인스턴스')
        else for(const [k,a] of Object.entries(d.shape.attributes)){
          const b=n.shape.attributes[k]
          if(!b||b.size!==a.size||b.data.constructor!==a.data.constructor){worst=Infinity;o.first??='속성 없음: '+k;break}
          if(a.data instanceof Float32Array)worst=Math.max(worst,row(o,a.data,b.data,i*a.size,i*a.size+a.size,d.key+' '+k))
          else for(let j=i*a.size;j<i*a.size+a.size;j++)if(a.data[j]!==b.data[j]){worst=Math.max(worst,Infinity);o.first??=`${d.key} ${k}[${j}] 웹 ${a.data[j]} Rust ${b.data[j]}`}
        }
        o[worst===0?'exact':worst<=limit?'near':'off']++
      }
    }
    if(n&&(!only||only.has(d.owner))){
      const o=at(d.owner)
      if(size(n)>size(d)){o.extra+=size(n)-size(d);o.first??=`${d.key}: 웹 ${size(d)}개, Rust ${size(n)}개`}
      if(d.material.name&&n.key!==d.key){o.flags++;o.first??=`재질 이름: 웹 ${d.key} Rust ${n.key}`}
      if(d.instances&&n.shape.hash!==d.shape.hash){o.flags++;o.first??=d.key+' 인스턴스의 도형이 다름'}
      for(const f of ['visible','order','layers','cast','receive','culled'])if(n[f]!==undefined&&n[f]!==d[f]){o.flags++;o.first??=`${d.key} ${f}: 웹 ${d[f]} Rust ${n[f]}`}
      if(d.shape.index&&!isDeepStrictEqual([...d.shape.index],[...n.shape.index??[]])){o.flags++;o.first??=d.key+' 인덱스가 다름'}
      if(d.world.some((v,i)=>Math.abs(v-n.world[i])>1e-9)){o.flags++;o.first??=d.key+' 배치 행렬이 다름'}
      if(n.material)for(const text of materialDifferences(d.material,n.material)){o.flags++;o.first??=d.key+' '+text}
    }
  }
  for(const n of free){const o=at(n.owner??'?');if(!seen(n)){o.unseen+=size(n);continue};o.extra+=size(n);o.first??=`웹에 없는 그리기: ${n.key} ${size(n)}개`}
  return result
}
export const passed=r=>!r.off&&!r.missing&&!r.extra&&!r.flags
