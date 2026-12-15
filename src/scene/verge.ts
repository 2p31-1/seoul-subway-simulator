import * as T from 'three'
import {Batch,random,tint,type ProfilePoint} from './geometry.ts'
import {tree} from './seoul-facades.ts'
import {gyeonguiBank,gyeonguiMargin,outerRail} from './gyeongui.ts'
import {weatherAbsorber} from './concrete-weathering.ts'
import type {Course} from '../course.ts'
import type {SeoulLand} from './seoul-land.ts'

// Track batches can be built before the closest road tile is visible.
export const vergeLand=new WeakMap<Course,Pick<SeoulLand,'plantingClear'>&Partial<Pick<SeoulLand,'ground'|'railPierClear'>>>()

// Observed from the Incheon → Yeoncheon cab (vVKWyFbRGKY). Distances are
// estimated fractions of each station interval. Side is relative to that
// recording, never to the driver's choice of local/express or direction.
type Run=[from:number,to:number,side:-1|0|1,style:'grey'|'sand'|'mint'|'glass'|'concrete'|'hood'|'stripe']
const walls:Record<string,Run[]>={
  '인천 동인천':[[.66,.96,-1,'grey']],
  '동인천 도원':[[.2,.98,-1,'grey']],
  '도원 제물포':[[0,.88,-1,'sand']],
  '제물포 도화':[[.08,.87,-1,'sand']],
  '도화 주안':[[0,.84,-1,'grey']],
  '주안 간석':[[.26,.93,-1,'grey'],[.36,.83,1,'sand']],
  '간석 동암':[[.04,.74,-1,'sand'],[.14,.93,1,'grey']],
  '동암 백운':[[0,.86,-1,'grey'],[.34,.75,1,'glass']],
  '백운 부평':[[.1,.46,1,'grey']],
  '부평 부개':[[.71,.97,-1,'mint']],
  '부개 송내':[[.05,.86,-1,'grey']],
  '송내 중동':[[.05,.83,-1,'grey'],[.37,.85,1,'glass']],
  '중동 부천':[[.1,.74,-1,'grey'],[.22,.82,1,'grey']],
  '부천 소사':[[.05,.97,0,'grey']],
  '소사 역곡':[[0,.56,-1,'sand'],[.31,.85,1,'grey']],
  '역곡 온수':[[.08,.93,-1,'sand'],[.52,.9,1,'grey']],
  '온수 오류동':[[0,.65,-1,'sand'],[.13,.54,1,'glass']],
  '오류동 개봉':[[.14,.72,1,'grey'],[.54,.94,-1,'grey']],
  '개봉 구일':[[0,.36,-1,'grey']],
  '광운대 월계':[[.44,.98,-1,'mint']],
  '월계 녹천':[[.12,.82,-1,'mint']],
  '녹천 창동':[[.12,.74,-1,'grey']],
  '창동 방학':[[.08,.96,-1,'mint']],
  '방학 도봉':[[.05,.96,0,'mint']],
  '도봉산 망월사':[[.31,.94,0,'mint']],
  '망월사 회룡':[[.06,.82,-1,'mint'],[.14,.74,1,'glass']],
  '회룡 의정부':[[.16,.65,-1,'grey']],
  '가능 녹양':[[.11,.94,1,'mint']],
  '녹양 양주':[[.06,.65,-1,'mint']],
  '양주 덕계':[[.54,.91,-1,'grey']],
  '덕계 덕정':[[.16,.78,-1,'sand'],[.4,.96,1,'grey']],
  '덕정 지행':[[.18,.83,-1,'sand'],[.26,.94,1,'mint']],
  '동두천중앙 보산':[[.58,.96,0,'mint']],
  '보산 동두천':[[.05,.58,0,'mint']],
  '동두천 소요산':[[.12,.51,1,'grey']],
  '청산 전곡':[[.52,.94,-1,'glass']],
  // Short acoustic runs visible at 2:24:10, 2:30:30 and 2:31:00.
  '전곡 연천':[[.018,.072,-1,'grey'],[.796,.882,0,'concrete'],[.919,.979,1,'glass']],
  // Gyeongbu and Janghang sections, Kwangwoon Univ. → Sinchang
  // S9hQu2RW5nw, station progress strip checked at 3800…8570 s.
  '의왕 성균관대':[[.29,.66,-1,'grey']],
  '성균관대 화서':[[.14,.72,1,'glass']],
  '세류 병점':[[.61,.86,-1,'sand']],
  '병점 세마':[[.09,.57,-1,'mint']],
  '세마 오산대':[[.5,.98,-1,'mint']],
  '오산대 오산':[[0,.27,-1,'mint'],[.28,.79,-1,'grey'],[.29,.73,1,'sand']],
  '서정리 평택지제':[[.15,.51,-1,'grey'],[.19,.42,1,'glass']],
  '직산 두정':[[.32,.59,-1,'glass']],
  '두정 천안':[[.12,.46,-1,'grey']],
  '천안 봉명':[[.07,.95,0,'glass']],
  '봉명 쌍용':[[.18,.77,-1,'glass'],[.55,.92,1,'grey']],
  '쌍용 아산':[[.08,.63,0,'glass']],
  // K5031 (0XOtOw_jRxs 560–700 s), right side towards Seoul.
  '월롱 금촌':[[.67,.94,1,'glass']],
  '금촌 금릉':[[.08,.31,1,'glass']],
  // OSM ways 402146077, 402156756, 402156761 and 407977627.
  // The mapped wall runs are approximate, finish inferred.
  '야당 탄현':[[.5,.67,-1,'grey']],
  '탄현 일산':[[.24,.37,-1,'grey'],[.51,.88,-1,'grey']],
  '대곡 능곡':[[.58,.79,-1,'grey']],
  // KORAIL Rtw5IQgPVdw: yellow lower panels with angled glazing at
  // 730 s, cream and teal stripes at 900–1030 s before Korea Aerospace.
  '능곡 행신':[[.44,.7,-1,'hood']],
  '행신 강매':[[.2,.79,-1,'sand']],
  '강매 한국항공대':[[.08,.87,-1,'stripe']],
  // OSM barrier=wall + wall=noise_barrier, projected onto the adjacent tracks.
  '왕십리 청량리':[[.22,.4,1,'grey'],[.22,.37,-1,'grey']],
  '구리 도농':[[.51,.78,-1,'glass'],[.52,.75,1,'glass']],
  '김포공항 계양':[[.81,.88,1,'grey'],[.79,.81,-1,'grey']],
  '계양 검암':[[.14,.24,1,'glass']]
}

export function barriers(c:Course,a:number,z:number){
  const p=c.before((a+z)/2),q=c.stations[p.index+1]
  const first=p.stop.name,last=q.stop.name
  const forward=walls[first+' '+last]
  const runs=forward??walls[last+' '+first]??[]
  const sign=c.layoutSign((a+z)/2)*(forward?1:-1)
  const at=(f:number)=>p.d+(q.d-p.d)*(forward?f:1-f)
  return runs.flatMap(([start,end,side,style])=>{
    const first=Math.max(at(forward?start:end),p.d+p.half+6)
    const last=Math.min(at(forward?end:start),q.d-q.half-6)
    const u=Math.max(a,first),v=Math.min(z,last)
    return v>u?[{a:u,z:v,side:side*sign,style,first,last}]:[]
  })
}

// Staggered perforated facing with rain streaks. UVs follow the wall,
// including on curves. The fine openings merge in the lower mip levels.
function acousticPanel(b:Batch){
  if(b.kit.has('absorber'))return 'absorber'
  const size=512,texels=new Uint8Array(size*size*4),rng=random(4235)
  for(let y=0;y<size;y++){
    for(let x=0;x<size;x++){
      const offset=(y*size+x)*4
      const hole=((x+((y>>2)%2)*2)%4-1)**2+(y%4-1)**2
      const value=(hole===0?101:hole===1?225:244)+(rng()-.5)*21
      texels[offset]=texels[offset+1]=texels[offset+2]=Math.min(255,value)
      texels[offset+3]=255
    }
  }
  const map=b.kit.keep(new T.DataTexture(texels,size,size))
  map.wrapS=map.wrapT=T.RepeatWrapping
  map.generateMipmaps=true;map.minFilter=T.LinearMipMapLinearFilter;map.magFilter=T.LinearFilter
  map.anisotropy=4;map.needsUpdate=true
  const key=b.kit.set('absorber',new T.MeshStandardMaterial({map,roughness:.79,metalness:.13}))
  weatherAbsorber(b.kit)
  return key
}

function barrier(b:Batch,run:ReturnType<typeof barriers>[number],side:number,axis:(d:number)=>number){
  const {a,z,style}=run,top=style==='hood'?4.7:style==='stripe'?4.4:style==='mint'?3.5:style==='sand'?4.15:3.18
  const dir=b.course.dir,origin=(dir>0?run.first:run.last)-dir*(side*dir*b.course.layoutSign((a+z)/2)>0?67:0)
  const x=(d:number)=>side*(Math.max(side*axis(d),outerRail(b.course,d,side))+(style==='hood'?3.87:3.36))
  const base=outerRail(b.course,(a+z)/2,side)>6?-12:-1.58
  const sweep=(key:string,p:ProfilePoint[],color:number)=>b.sweep(key,a,z,p,color,2.6,2,x)
  sweep('cement',[[-.17,base,.28],[-.17,-.48,.52],[-.17,.28,.72],[.17,.28],[.17,-.48,.52],[.17,base,.28]],0xa49c8f)
  // Align panel joints to the wall, not the 60 m streaming boundaries.
  const joints=(pitch:number,draw:(d:number)=>void)=>{
    const count=Math.ceil((run.last-run.first)/pitch),span=(run.last-run.first)/count
    for(let i=Math.max(0,Math.floor((a-run.first)/span));i<=count;i++){
      const d=i===count?run.last:run.first+i*span
      if(d>z||d===z&&z<run.last)break
      if(d>=a)draw(d)
    }
  }
  if(style==='concrete'){
    // vVKWyFbRGKY 9030 s: plain cast faces, recessed joints and a
    // projecting coping on both sides of the Yeoncheon approach.
    const profile:ProfilePoint[]=[[-.15,.25,.57],[-.15,.53,.82],[-.15,2.01],[-.15,2.13,.72],
      [.15,2.13,.72],[.15,2.01],[.15,.53,.82],[.15,.25,.57]]
    b.sweep('cast-panel',a,z,profile,0x999d9c,2.6,1.1,x,undefined,false,undefined,origin)
    sweep('cement',[[-.19,2.1,.57],[-.19,2.21],[-.16,2.235],[.16,2.235],[.19,2.21],[.19,2.1,.57]],0xc7c7bb)
    joints(4,d=>b.box('base',d,x(d),1.18,.316,1.87,.029,0x767778))
    return
  }
  const color={grey:0xb8b6ac,sand:0xc5af91,mint:0x468d74,glass:0xb1b6b4,hood:0xd5a135,stripe:0xc7b596}[style]
  // The Banghak panels have a clear viewing strip between two green bands.
  const limit=style==='hood'?1.73:style==='mint'?1.27:style==='glass'?top-1.27:top
  const upper=style==='mint'?1.91:top
  const patina=(d:number,_x:number,y:number)=>.91+.06*Math.cos(d*.73)+.03*Math.cos(d*2.7)-.29*Math.exp(-y*1.8)
  const panel=(bottom:number,height:number,paint:number)=>{
    const rows=Math.ceil(height/.51),profile:ProfilePoint[]=[]
    for(let i=0;i<rows;i++){
      const y=bottom+height*i/rows
      profile.push([0,y,.43],[-side*.025,y+.019,.99],[-side*.025,y+height/rows,.87])
    }
    b.sweep(acousticPanel(b),a,z,profile,paint,2.3,1.1,x,patina,false,undefined,origin)
  }
  if(style==='stripe'){
    panel(.25,.98,color)
    panel(1.23,1.02,0x2f6259)
    panel(2.25,top-2.25,color)
  }else panel(.25,limit-.25,color)
  if(upper<top)panel(upper,top-upper,0x6eaa54)
  if(limit<top){
    if(!b.kit.has('acrylic'))b.kit.set('acrylic',new T.MeshStandardMaterial({opacity:.27,transparent:true,roughness:.19,metalness:.21,depthWrite:false}))
    sweep('acrylic',[[0,limit],[0,upper]],0x7d9f9e)
    for(const y of [limit,upper])sweep('base',[[-.05,y-.04],[-.05,y],[.05,y],[.05,y-.04]],0x7d8381)
  }
  if(style==='hood'){
    sweep('acrylic',[[0,top],[-side*.48,top+.86]],0x92abad)
    sweep('steel',[[-side*.54,top+.79],[-side*.54,top+.89],[-side*.42,top+.89]],0x656e68)
    sweep('steel',[[-.036,3.14],[-.036,3.22],[.036,3.22],[.036,3.14]],0x686f6b)
  }
  sweep('base',[[-.093,top-.085],[-.093,top],[.093,top],[.093,top-.085]],0x676968)
  joints(3,d=>{
    b.box('base',d,x(d),top/2,.174,top+.015,.103,0x676b69)
    b.box('steel',d,x(d)-side*.087,top/2,.025,top,.137,0x989e99)
    b.box('steel',d,x(d),.32,.255,.09,.26,0x605e57)
    if(style==='hood')b.box('steel',d,x(d)-side*.24,top+.43,.13,1.02,.115,0x777d78,0,0,side*.509)
    if(limit<top)b.box('rubber',d,x(d),(upper+limit)/2,.037,upper-limit,.183,0x414544)
  })
}

function blades(){
  const rng=random(943),xyz:number[]=[],colors:number[]=[]
  for(let i=0;i<29;i++){
    const a=i*2.4,s=Math.sin(a),c=Math.cos(a),r=.25*rng()
    const x=r*c,z=r*s,h=.34+rng()*.68,w=.009+rng()*.022
    const lean=r+.06+rng()*.28
    const base=[x-w*s,0,z+w*c],edge=[x+w*s,0,z-w*c]
    const mid=[x+c*lean*.3,h*.58,z+s*lean*.3],tip=[x+c*lean+.095,h,z+s*lean]
    const back=[mid[0]+1.28*w*s,mid[1],mid[2]-1.28*w*c]
    xyz.push(...base,...edge,...mid,...edge,...back,...mid,...mid,...back,...tip)
    const tone=.52+rng()*.7
    for(const f of [.21,.23,.89,.23,.89,.89,.89,.89,1.72])colors.push(tone*f,tone*f,tone*f*.84)
  }
  const g=new T.BufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute(xyz,3))
  g.setAttribute('color',new T.Float32BufferAttribute(colors,3))
  g.computeVertexNormals()
  return g
}
const tuft=blades()
// A tuft only spans a few pixels at distance. Cull the whole instanced
// group per streamed section without throwing away the shared geometry.
export function trimGrass(b:Batch){
  for(const mesh of [...b.group.children]){
    if(!(mesh instanceof T.InstancedMesh)||mesh.geometry!==tuft)continue
    const lod=new T.LOD()
    lod.position.copy(mesh.boundingSphere!.center)
    mesh.position.copy(lod.position).negate()
    mesh.castShadow=false
    lod.addLevel(mesh,0)
    lod.addLevel(new T.Group(),115,.1)
    b.group.add(lod)
  }
}
export function grassClump(b:Batch,d:number,x:number,y:number,height:number,rng:()=>number){
  if(!b.kit.has('blade'))b.kit.set('blade',new T.MeshStandardMaterial({vertexColors:true,roughness:1}))
  const width=.2+height*.81
  b.place(tuft,'blade',d,x,y-.025,width,height,width,tint(rng()<.21?0xad9054:0x73813b,.62+.49*rng()),rng()*6)
}

export function verge(b:Batch,a:number,z:number,side:number,axis:(d:number)=>number,deck=false){
  const runs=barriers(b.course,a-3,z+3).filter(run=>!run.side||run.side===side)
  for(const run of runs)if(run.a<z&&run.z>a)
    barrier(b,{...run,a:Math.max(a,run.a),z:Math.min(z,run.z)},side,axis)
  if(deck)return false
  const margin=gyeonguiMargin(b.course,(a+z)/2,side)
  if(margin&&margin.kind!=='field'){
    gyeonguiBank(b,a,z,side,axis,margin)
    return true
  }
  // Brambles on the cut slope outside the fence. Leave access to the
  // drainage walk and avoid shrubs poking through acoustic glazing.
  // Sample in fixed slots from the same station in both directions.
  // A skipped plant must not shift all its neighbours when a section reloads.
  const c=b.course,p=c.before((a+z)/2),q=c.stations[p.index+1]
  const north=p.stop.name==='연천'&&q.stop.name==='전곡'?p:q.stop.name==='연천'&&p.stop.name==='전곡'?q:undefined
  const land=vergeLand.get(c),origin=c.dir>0?p.d:q.d
  const bank=side*c.layoutSign((a+z)/2)*c.dir
  const start=Math.min((a-origin)*c.dir,(z-origin)*c.dir)
  const finish=start+z-a
  if(b.kit.has('Seoul foliage'))for(let i=Math.floor(start/2.1);i*2.1<finish;i++){
    const scrub=random(Math.imul(i,2654435761)+bank*981)
    const s=(i+.1+scrub()*.8)*2.1,d=origin+c.dir*s
    if(d<a||d>=z||runs.some(r=>d>r.first-3&&d<r.last+3))continue
    const f=north?Math.abs(d-north.d)/(q.d-p.d):0
    // vVKWyFbRGKY 8760–8970 s. Open views across the paddies between
    // two denser patches. Cover and station fractions are estimates.
    const dense=f>.24&&f<.43||f>.8&&f<.91
    const threshold=dense?-.5:margin?.kind==='field'?.83:north?.54:.19
    if(Math.sin(s*.066+bank*3)+Math.sin(s*.31+bank)*.39<scrub()*.88+threshold)continue
    const plant=(offset:number,height:number,width:number)=>{
      // Same two straight grades as the open bank in way.ts.
      const y=offset<4.8?-.48-(offset-3.06)*1.16/1.74:-1.64-(offset-4.8)*6.56/4.3
      const pt=b.coord(d,axis(d)+side*offset,y)
      const salt=scrub()*4294967296
      if(land&&!land.plantingClear(pt.x,pt.z,width))return
      tree(b,pt.x,pt.y,pt.z,height,random(salt),width,true)
    }
    plant(4.43+scrub()*.53,1.6+scrub()*1.92,1.72+scrub()*1.3)
    if(dense&&scrub()<.53)plant(5.21+scrub()*.64,3.2+scrub()*2.3,2.5+scrub()*1.5)
  }
  const rng=random(Math.floor(a*7919)+side*377)
  for(let d=a+rng();d<z;d+=.27+rng()*.8){
    const patch=.49+.26*Math.sin(d*.47+side)+.31*Math.sin(d*.124+side*2)
    if(rng()>patch)continue
    const wall=runs.some(r=>d>=r.a&&d<=r.z)
    const u=2.97+rng()*(wall?.13:.72)
    grassClump(b,d,axis(d)+side*u,-.48-Math.max(0,u-3.06)*.67,.13+patch*rng()*(wall?.16:.66),rng)
    if(rng()<.44){
      const inner=1.99+rng()*.29
      grassClump(b,d,axis(d)+side*inner,-.31-(inner-1.72)*.13/.81,.09+rng()*.18,rng)
    }
  }
  return false
}
