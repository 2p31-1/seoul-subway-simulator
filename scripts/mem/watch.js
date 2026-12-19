// 노선을 바꾼 뒤 앞 장면이 실제로 수거되는지 약한 참조로 확인한다.
// memory.mark()는 지금 장면의 주요 객체를 기억하고, memory.note(이름)이 남은 것을 세어 적는다.
{
const marks=[]
const bytes=new Set()
const size=g=>{
  let n=0
  const add=a=>{const b=(a?.data??a)?.array?.buffer;if(b&&!bytes.has(b)){bytes.add(b);n+=b.byteLength}}
  for(const k in g.attributes)add(g.attributes[k])
  add(g.index)
  for(const k in g.morphAttributes)g.morphAttributes[k].forEach(add)
  return n
}
memory.mark=name=>{
  const w=host.world,k=host.packer,geometries=new Set(),instances=new Set()
  w.scene.traverse(o=>{if(o.geometry)geometries.add(o.geometry);if(o.instanceMatrix)instances.add(o.instanceMatrix)})
  const weak=s=>[...s].map(v=>new WeakRef(v))
  marks.push({name,one:Object.fromEntries(Object.entries({game:game.current,world:w,packer:k,scene:w.scene,kit:w.kit,sim:w.sim}).map(([n,v])=>[n,new WeakRef(v)])),
    geometries:weak(geometries),instances:weak(instances)})
}
memory.packer=k=>{
  if(!k)return null
  const out={objects:k.objects.size,probes:k.probeOf.size,programs:k.programs.size,lists:k.lists.size}
  for(const n in k.sent)out[n]=k.sent[n].size
  bytes.clear()
  let geometry=0,instance=0,canvases=0,ops=0,pixels=0
  const seen=new Set()
  for(const o of k.objects.keys()){
    if(o.geometry&&!seen.has(o.geometry)){seen.add(o.geometry);geometry+=size(o.geometry)}
    for(const a of [o.instanceMatrix,o.instanceColor])if(a&&!bytes.has(a.array.buffer)){bytes.add(a.array.buffer);instance+=a.array.byteLength}
    for(const m of [o.material].flat())for(const n of ['map','normalMap','roughnessMap','emissiveMap','alphaMap','bumpMap']){
      const d=m?.[n]?.source.data
      if(!d||seen.has(d))continue
      seen.add(d)
      if(d.recorder){canvases++;ops+=d.recorder.log?.length??0}
      else if(d.data?.byteLength)pixels+=d.data.byteLength
    }
  }
  bytes.clear()
  return {...out,geometryBytes:geometry,instanceBytes:instance,canvases,canvasOps:ops,pixelBytes:pixels}
}
memory.note=label=>{
  const alive=marks.map(m=>({name:m.name,...Object.fromEntries(Object.entries(m.one).map(([n,r])=>[n,!!r.deref()])),
    geometries:m.geometries.filter(r=>r.deref()).length+'/'+m.geometries.length,
    instances:m.instances.filter(r=>r.deref()).length+'/'+m.instances.length}))
  memory.report(label,{alive,packer:memory.packer(globalThis.host?.packer)})
}
}
