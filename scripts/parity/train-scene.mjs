// Check that a .scn scene bundle carries everything the rolling stock needs.
//   node native/metal/scripts/scene-dump.mjs cab-k3-oksu -o /tmp/a.scn
//   node scripts/parity/train-scene.mjs /tmp/a.scn ...
// Format: docs/metal-parity/scn-format.md. Background: notes/train-screens.md.
import {readFileSync} from 'node:fs'
import {basename} from 'node:path'

const moving=['railPlug','railDoors','railSize','railMotion']
const rail=[...moving,'railHeadlamps','railNoise','railBays','railSeat','railFloor','railCloth','railProfile','railSeoul','railPitch','railDarkText']
let failed=0
for(const file of process.argv.slice(2)){
  const bytes=readFileSync(file)
  if(bytes.toString('latin1',0,4)!=='SCN1')throw Error(file+': not a scene bundle')
  const s=JSON.parse(bytes.toString('utf8',16,16+bytes.readUInt32LE(4)))
  // 16-byte header, padded JSON, then the arrays.
  const body=Math.ceil((16+bytes.readUInt32LE(4))/16)*16
  const u32=a=>new Uint32Array(bytes.buffer.slice(bytes.byteOffset+body+a.at,bytes.byteOffset+body+a.at+a.bytes))
  const by=list=>new Map(list.map(r=>[r.id,r]))
  const material=by(s.material),geometry=by(s.geometry),draw=by(s.draw),texture=by(s.texture),image=by(s.image),target=by(s.target)
  const faults=[],want=(ok,text)=>{if(!ok)faults.push(text)}
  const cars=s.draw.filter(d=>material.get(d.material)?.key?.startsWith('rail-v3-'))
  const kinds={}
  want(cars.length,'no rolling stock')
  const shadow=new Set()
  for(const d of cars){
    const m=material.get(d.material),g=geometry.get(d.geometry)
    kinds[m.key]=(kinds[m.key]??0)+1
    for(const a of ['position','normal','color','uv','railFinish','railSlide'])want(g?.attributes[a],m.key+' lacks attribute '+a)
    want(g?.attributes.railFinish?.type==='u8'&&!g.attributes.railFinish.normalized,'railFinish must stay raw bytes')
    want(g?.attributes.railSlide?.type==='i16'&&g.attributes.railSlide.normalized,'railSlide must be normalised i16')
    for(const u of rail)want(m.uniforms?.[u]!==undefined,m.key+' lacks '+u)
    want(m.program!=null,m.key+' has no program')
    // Collectors are clones, and Mesh.clone() drops the depth material. They
    // have no doors or straps, so the standard one casts the same shadow.
    want(d.depth!=null||/^current collector/.test(d.name),'draw '+d.name+' has no moving depth material')
    if(d.depth!=null)shadow.add(d.depth)
  }
  for(const id of shadow){
    const m=material.get(id)
    want(m?.key==='rail-depth','depth material key '+m?.key)
    for(const u of moving)want(m?.uniforms?.[u]!==undefined,'rail-depth lacks '+u)
  }
  const print=key=>{
    const m=s.material.find(m=>m.key===key),i=image.get(texture.get(m?.maps?.map)?.image)
    want(i?.kind==='canvas',key+' map is not a canvas')
    return i&&`${i.width}x${i.height} ${i.ops?.length??0} ops${i.pixels?'':', no pixels'}`
  }
  const atlas=print('rail-v3-atlas'),screen=print('rail-v3-screen')

  // The saloon camera rides on the leading car. Its own monitor is hidden
  // while a tile is drawn, or the feed would show itself.
  const feed=s.pass.filter(p=>p.name==='cctv')
  if(feed.length){
    want(feed.length===4||feed.length===1,'cctv passes '+feed.length)
    const t=target.get(feed[0].target.id),size=t.width+'x'+t.height
    want(size===(feed.length===4?'336x210':'256x160'),'cctv target '+size)
    const seen=s.image.filter(i=>i.kind==='target'&&i.target===t.id).map(i=>i.id)
    const maps=s.texture.filter(x=>seen.includes(x.image)).map(x=>x.id)
    const monitor=s.material.filter(m=>maps.includes(m.maps?.map))
    want(monitor.length===1&&monitor[0].toneMapped===false,'cctv monitor material')
    const own=new Set(s.draw.filter(d=>d.material===monitor[0]?.id).map(d=>d.id))
    want(own.size===1,'cctv monitor draws '+own.size)
    const lists=new Map()
    for(const p of s.pass){
      const key=p.name+(p.target?.face??'')
      const list=p.draws?u32(p.draws):lists.get(key)
      want(list,'pass '+p.name+' has no draw list')
      lists.set(key,list)
      const shown=list&&[...list].some(id=>own.has(id))
      want(shown===(p.name==='main'||p.name==='mirror'&&shown),p.name+(shown?' shows':' hides')+' the cctv monitor')
    }
    want(feed.every(p=>!p.shadows),'cctv redraws the shadow map')
    want(feed.every(p=>Math.abs(p.camera.fov-70)<1e-6&&p.camera.far===18),'cctv lens')
    if(feed.length===4){
      const tiles=feed.map(p=>p.target.scissor?.join()).sort().join(' ')
      want(tiles==='1,1,166,103 1,106,166,103 169,1,166,103 169,106,166,103','cctv tiles '+tiles)
      want(feed.every(p=>String(p.target.viewport)===String(p.target.scissor)),'cctv viewport differs from scissor')
    }
    want(s.pass.findIndex(p=>p.name==='cctv')<s.pass.findIndex(p=>p.name==='main'),'cctv after the main pass')
  }
  const list=Object.entries(kinds).map(([k,n])=>k.slice(8)+' '+n).join(', ')
  console.log(`${basename(file)}: ${list}; atlas ${atlas}; screen ${screen}; cctv ${feed.length}`)
  for(const f of new Set(faults))console.log('  fault: '+f)
  if(faults.length)failed++
}
process.exit(failed?1:0)
