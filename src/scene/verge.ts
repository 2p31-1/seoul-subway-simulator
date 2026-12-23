import * as T from 'three'
import {Batch,random,tint} from './geometry.ts'
import {centre,dangsan,noiseRuns,sections} from '../seoul/noise.ts'
import {tree} from './seoul-facades.ts'
import {gyeonguiBank,gyeonguiMargin,outerRail} from './gyeongui.ts'
import {weatherAbsorber} from './concrete-weathering.ts'
import {canvasMap} from './materials.ts'
import {railDecks} from './rail-ground.ts'
import {scrubLeg} from '../seoul/noise-w5.ts'
import {hapjeongHood} from './hapjeong-hood.ts'
import type {Course} from '../course.ts'
import type {SeoulLand} from './seoul-land.ts'

// Track batches can be built before the closest road tile is visible.
export const vergeLand=new WeakMap<Course,Pick<SeoulLand,'plantingClear'>&Partial<Pick<SeoulLand,'ground'|'railPierClear'|'joins'|'water'|'roofAt'|'street'|'yard'>>>()

// Observed from the Incheon → Yeoncheon cab (vVKWyFbRGKY). Distances are
// estimated fractions of each station interval. Side is relative to that
// recording, never to the driver's choice of local/express or direction.
type Run=[from:number,to:number,side:-1|0|1,style:keyof typeof sections]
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
  // 4460–4720 s and 5680, 6290 and 7500 s of the same recording.
  '회기 외대앞':[[.52,.86,0,'charcoal']],
  '외대앞 신이문':[[.16,.52,1,'charcoal']],
  '도봉 도봉산':[[.12,.5,-1,'mint']],
  '의정부 가능':[[.4,.88,1,'greenBand']],
  '지행 동두천중앙':[[.16,.84,0,'greenBand']],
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
  // 1:30:30, 1:34:00–1:35:10 and 1:38:10–1:39:00 of that recording.
  '오산 진위':[[.3,.5,-1,'glass']],
  '진위 송탄':[[.2,.5,-1,'lowSand'],[.52,.88,-1,'tan']],
  '송탄 서정리':[[.2,.55,-1,'greenBand'],[.56,.9,-1,'grey']],
  '서정리 평택지제':[[.28,.51,-1,'grey'],[.19,.42,1,'glass']],
  '직산 두정':[[.32,.59,-1,'glass']],
  '두정 천안':[[.12,.46,-1,'grey']],
  '천안 봉명':[[.07,.95,0,'glass']],
  '봉명 쌍용':[[.18,.5,-1,'slate'],[.5,.77,-1,'glass'],[.2,.5,1,'frostLow'],[.55,.92,1,'grey']],
  '쌍용 아산':[[.08,.63,0,'glass']],
  // Blue below and clear above, 2:29:30 up to the road bridge at .46, and
  // 2:34:50 after the one at .70. Then green glazing from 2:36:00.
  '탕정 배방':[[.2,.47,0,'slateGlass']],
  '배방 온양온천':[[.72,.94,0,'slateGlass']],
  '온양온천 신창':[[.04,.16,0,'lowGlass']],
  // Towards Seoul in ABSAeSrvsG8, 71:20–71:50 and 74:40. The road bridge
  // south of Anyang stands at .65.
  '명학 안양':[[.4,.63,-1,'grey'],[.67,.9,0,'grey']],
  '안양 관악':[[.55,.86,-1,'grey']],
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

export const routeBarriers=(c:Course)=>noiseRuns(c,walls)
// Fences on a kerb below the ballast top, open to what grows behind them.
export const openFence=/^(lowFence|bars|ivyFence|ivyBank|twinRail|whiteRail|pipeRail|waveRail|balustrade)$/
export function barriers(c:Course,a:number,z:number){
  return routeBarriers(c).filter(r=>r.first<z&&r.last>a)
    .map(r=>({...r,a:Math.max(a,r.first),z:Math.min(z,r.last)}))
}

// Only the approach faces cross the boundary between the regular deck
// and the bridge-specific mesh. The centre keeps its open railings.
export function dangsanWall(b:Batch,a:number,z:number,side:number,axis:(d:number)=>number){
  const c=b.course
  if(c.line.code!=='K2')return false
  const p=c.before((a+z)/2)
  const stop=c.dir>0?p:c.stations[p.index+1]
  if(stop.stop.code!=='237')return false
  const start=centre(c,stop)+c.dir*stop.half
  const panel=(d:number)=>(d-start)*c.dir/5
  const first=panel(c.dir>0?a:z),last=panel(c.dir>0?z:a)
  const hood=hapjeongHood(c)
  let covered=0
  for(let i=Math.max(0,Math.floor(first));i<last&&i<dangsan.length-1;i++){
    const [top,bend,tie]=dangsan[i],[end,lean]=dangsan[i+1]
    if(!top||!end)continue
    const lo=Math.max(first,i),hi=Math.min(last,i+1)
    // The tall faces at the north end belong to the hood over both tracks.
    const at=start+5*c.dir*(lo+hi)/2
    if(hood&&at>hood.a&&at<hood.z){covered+=hi-lo;continue}
    const point=(u:number,t:number,x=0)=>{
      const d=start+5*c.dir*u,f=u-i
      const inset=(bend+(lean-bend)*f)*Math.max(0,5*t-4)**2
      return b.coord(d,axis(d)+side*(2.57-inset+x),.28+(top+(end-top)*f-.28)*t)
    }
    const north=i>dangsan.length/2,rows=north?10:5
    for(let j=0;j<rows;j++){
      const t=j/rows,s=(j+.06)/rows,v=(j+1)/rows
      b.quad('steel',point(lo,t),point(hi,t),point(hi,s),point(lo,s),0x586360)
      b.quad('paint',point(lo,s),point(hi,s),point(hi,v),point(lo,v),north?0x677681:0xbec6bf)
    }
    b.quad('steel',point(lo,1,-.08),point(hi,1,-.08),point(hi,1,.08),point(lo,1,.08),0x798482)
    if(lo===i){
      for(const [t,v] of [[0,.8],[.8,.9],[.9,1]])b.rod('steel',point(i,t),point(i,v),.07,0x657572,.16)
      if(tie){
        const d=start+5*c.dir*i,x=axis(d)+side*(2.57-bend)
        b.box('steel',d,x,(tie+top)/2,.16,tie-top,.14,0x788282)
        if(side>0)b.box('steel',d,axis(d)/2,tie+.08,axis(d)+2*(2.65-bend),.16,.18,0x788282)
      }
    }
    covered+=hi-lo
  }
  return covered>=last-first-1e-5
}

// Staggered perforated facing with rain streaks. UVs follow the wall,
// including on curves. The fine openings merge in the lower mip levels.
export function acousticPanel(b:Batch){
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

// Creeper over the screens beside the Gyeongwon Line: overlapping leaves in
// a few greens, darker where the layer is thin.
export function creeper(b:Batch){
  if(b.kit.has('creeper'))return
  const map=b.kit.keep(canvasMap(512,512,(c,w,h)=>{
    c.fillStyle='#222e16';c.fillRect(0,0,w,h)
    const rng=random(7717),tones=['#2f4420','#3b5526','#48662c','#557534','#66863f','#3f5a2c']
    for(let i=0;i<5200;i++){
      const x=rng()*w,y=rng()*h,r=4+rng()*7,t=rng()*Math.PI
      c.fillStyle=tones[Math.min(5,Math.floor(rng()*4+i/2600))]
      // Repeat leaves that cross an edge, so that the print tiles.
      for(const u of [x,x-w])for(const v of [y,y-h]){
        if(u< -12||v< -12)continue
        c.beginPath();c.ellipse(u,v,r,r*.62,t,0,Math.PI*2);c.fill()
      }
    }
  }))
  map.wrapS=map.wrapT=T.RepeatWrapping;map.anisotropy=4
  b.kit.set('creeper',new T.MeshStandardMaterial({map,roughness:.95}))
}

// White railing beside the Bukhan River at Baegyang-ri (xd6NO3G6Lh8 705,
// 765, 789 s): a double line runs in waves, bars below each crest, nested arcs
// in each trough and a white half disc on the slope between. One wave is
// drawn at a time. Its length is taken from the posts, two to a wave.
function waves(b:Batch,from:number,long:number,axis:(d:number)=>number){
  const white=0xe6e7e2,grey=0xb9bebd
  const at=(t:number,y:number)=>b.coord(from+t*long,axis(from+t*long),y)
  const strip=(t:number,y:number,u:number,v:number,h:number,color=white)=>
    b.quad('steel',at(t,y-h/2),at(u,v-h/2),at(u,v+h/2),at(t,y+h/2),color)
  const top=(t:number)=>.88+.38*Math.cos(2*Math.PI*t),n=14
  for(let i=0;i<n;i++)for(const drop of [0,.15])
    strip(i/n,top(i/n)-drop,(i+1)/n,top((i+1)/n)-drop,.04)
  // The crest is at both ends of the drawn wave, the trough in its middle.
  for(let i=0;i<20;i++){
    const t=(i+.5)/20,y=top(t)-.15
    if(y<.42)continue
    b.quad('steel',at(t-.002,.24),at(t+.002,.24),at(t+.002,y),at(t-.002,y),grey)
  }
  for(let k=0;k<5;k++){
    const w=.235-.038*k,y=.98-.13*k,rise=.27-.035*k
    for(let i=0;i<6;i++){
      const u=i/3-1,v=(i+1)/3-1
      strip(.5+w*u,y+rise*(1-u*u),.5+w*v,y+rise*(1-v*v),.032)
    }
  }
  for(const t of [.25,.75])for(let i=0;i<4;i++){
    const u=Math.PI*i/4,v=Math.PI*(i+1)/4,r=.1
    b.quad('steel',at(t+r*Math.cos(u),.97),at(t+r*Math.cos(v),.97),
      at(t+r*Math.cos(v),.97+.34*Math.sin(v)),at(t+r*Math.cos(u),.97+.34*Math.sin(u)),0xf4f4f0)
  }
  for(const t of [0,.5])b.box('steel',from+t*long,axis(from+t*long),.75,.07,1.04,.07,0xd3d6d2)
}
// A wall with its own line and level, instead of one beside the outer rail.
// The plinth reaches `deep` metres below the rail.
type Place={x(d:number):number,lift(d:number):number,deep?:number}
export function barrier(b:Batch,run:ReturnType<typeof barriers>[number],side:number,axis:(d:number)=>number,place?:Place){
  const {a,z,style}=run
  const {strips,ribs,cast,top,knee,foot,bend,pitch,post,setback,parapet}=sections[style]
  const dir=b.course.dir,origin=(dir>0?run.first:run.last)-dir*(side*dir*b.course.layoutSign((a+z)/2)>0?67:0)
  // In the cutting the screen sits on the existing retaining wall. The
  // cable brackets stay at rail level while the panes rise with the street.
  const cutting=style==='cutting'
  // On the Goyang and Incheon cuts the concrete is already part of the
  // formation. Keep the mesh on its coping, even on a descending ramp.
  const at=(run.first+run.last)/2
  const mounted=cutting||(style==='topMesh'||style==='frost')&&b.course.surfaceLevel(at)>b.course.frame(at).y
  const sill=style==='topMesh'?2.24:foot
  // Between Gwangun University and Sangbong the screens hide the low wall
  // of the cutting, so they stand on its inner face.
  const faced=b.course.line?.code==='KfG'&&!mounted&&b.course.surfaceLevel(at)>b.course.frame(at).y-.8
  const offset=mounted?2.83:faced?2.42:setback
  const x=place?.x??((d:number)=>side*(Math.max(side*axis(d),outerRail(b.course,d,side))+offset))
  const lift=place?.lift??((d:number)=>mounted?Math.max(0,b.course.surfaceLevel(d)-b.course.frame(d).y+.86-sill):0)
  const height=mounted||place?(d:number,_:number,y:number)=>y+lift(d):undefined
  if(cutting){
    for(const y of [.55,.67,.79]){
      b.sweep('steel',a,z,[[-side*.23,y-.035],[-side*.30,y-.03],[-side*.30,y+.03],[-side*.23,y+.035]],0x46433f,2,2,x)
    }
  }else if(place){
    b.sweep('cement',a,z,[[-.17,-(place.deep??7),.28],[-.17,foot,.72],[.17,foot],[.17,-(place.deep??7),.28]],0xa49c8f,2.6,2,x,undefined,false,undefined,origin,height)
  }else if(parapet){
    // Same faces as the plain EverLine parapet, a little proud of it.
    // On a bank the kerb reaches down into the slope behind it.
    const low=style.startsWith('bank')?-1:-.4
    b.sweep('cement',a,z,[[-side*.15,low,.2-low],[-side*.15,foot],[side*.15,foot],[side*.15,low]],parapet,2,2.5,x)
  }else if(!mounted){
    const base=outerRail(b.course,(a+z)/2,side)>6?-12:-1.58
    // The foot of the Gwangun University screens is as pale as the panels (56182).
    // On the Gyeongui-Jungang and Gyeongchun viaducts the face stands in the open
    // air, without the soot of a wall at the foot of a bank.
    const mid=(a+z)/2,open=!faced&&/^K[cf]/.test(b.course.line?.code??'')&&railDecks(b.course).some(p=>mid>=p.a&&mid<p.z)
    const pale=faced?.95:open?.88:undefined
    b.sweep('cement',a,z,[[-.17,base,pale??.28],[-.17,-.48,pale??.52],[-.17,foot,pale??.72],[.17,foot],[.17,-.48,pale??.52],[.17,base,pale??.28]],faced?0xc9c5b9:open?0xb7b6af:style==='stoneRib'?0xd2dadf:0xa49c8f,2.6,2,x)
    // Carry the plinth back to the viaduct slab, outside the OCS feet. A wall
    // that stands well away from the ballast has soil before it.
    if(offset<5)b.sweep('cement',a,z,[[-side*(offset-2.6),-.51],[-side*.17,-.51]],0x96948b,2,2,x)
  }
  // Align panel joints to the wall, not the 60 m streaming boundaries.
  const joints=(pitch:number,draw:(d:number)=>void)=>{
    const count=Math.ceil((run.last-run.first)/pitch),span=(run.last-run.first)/count
    for(let i=Math.max(0,Math.floor((a-run.first)/span));i<=count;i++){
      const d=i===count?run.last:run.first+i*span
      if(d>z||d===z&&z<run.last)break
      if(d>=a)draw(d)
    }
  }
  // The rear-facing cut at 25:12 shows one line of pale dividers between
  // the tracks. Draw it once, on the midpoint of the 3.86 m track spacing.
  if(side>0&&(style==='bronze'||style==='bronzeGlass'||cutting)){
    const mid=(d:number)=>axis(d)/2
    b.sweep('cement',a,z,[[-.057,-.39],[-.057,.91],[.057,.91],[.057,-.39]],0xb5aca3,2,2,mid)
    joints(2.5,d=>b.box('column',d,mid(d),.29,.15,1.34,.08,0xe1dbca))
  }
  // Gyeonggi Gwangju: corrugated shoulders and open hoops spanning
  // the two tracks. Only the ribs cross the catenary at the crown.
  if(style==='arch'){
    b.sweep('steel',a,z,[[0,top],[-side*.14,7.62],[-side*.5,8.45],[-side*1.09,9.04]],0xaaa399,2,2,x)
    joints(pitch,d=>{
      const p=(u:number,y:number)=>b.coord(d,x(d)-side*u,y)
      // Half the track spacing on the straight before Chowol.
      const ribs=[p(0,top),p(.14,7.62),p(.5,8.45),p(1.09,9.04),p(2.81,9.74),b.coord(d,axis(d)-side*2.15,10.05)]
      for(let j=1;j<ribs.length;j++)b.rod('steel',ribs[j-1],ribs[j],.075,post,.13)
    })
  }
  const patina=(d:number,_x:number,y:number)=>.91+.06*Math.cos(d*.73)+.03*Math.cos(d*2.7)-.29*Math.exp(-y*1.8)
  for(const [key,color,points] of strips){
    if(key==='acrylic-smoke'&&!b.kit.has(key))b.kit.set(key,new T.MeshStandardMaterial({
      opacity:.66,transparent:true,roughness:.24,metalness:.05,depthWrite:false
    }))
    if(key==='acrylic'&&!b.kit.has(key))b.kit.set(key,new T.MeshStandardMaterial({
      opacity:.37,transparent:true,roughness:.19,metalness:.21,depthWrite:false
    }))
    if(key==='creeper')creeper(b)
    const panel=key==='absorber'
    b.sweep(panel?acousticPanel(b):key,a,z,points.map(([u,y,k])=>[side*u,y,k]),color,
      panel?2.3:2.6,2,x,panel?patina:undefined,false,undefined,origin,height)
  }
  if(style==='waveRail')joints(pitch,d=>{
    if(d+pitch<=run.last+.01)waves(b,d,Math.min(pitch,run.last-d),x)
  })
  if(style==='wireCoil'){
    // Loops of .7 m, drawn as one flat ribbon of eight chords a turn.
    const n=8,turn=.55,at=(k:number)=>{
      const d=run.first+k*turn/n,t=k*Math.PI*2/n
      return [d,x(d)-side*(.1-.35*Math.cos(t)),top+.3+.35*Math.sin(t)+lift(d)] as const
    }
    for(let k=Math.ceil((a-run.first)*n/turn);run.first+(k+1)*turn/n<=z;k++){
      const [d,u,h]=at(k),[e,v,g]=at(k+1)
      b.quad('steel',b.coord(d,u,h),b.coord(d,u,h+.028),b.coord(e,v,g+.028),b.coord(e,v,g),0x8f9594)
    }
  }
  const picket=style==='picketFence'?.045:.028
  if(ribs.length)joints(picket>.03?.14:.2,d=>{
    const rise=lift(d)
    for(const [y,h,u,v] of ribs){
      const low=x(d)+side*(u-.036),high=x(d)+side*(v-.036)
      b.quad(style==='parapetRib'?'paint':'steel',b.coord(d,low,y+rise),b.coord(d+picket,low,y+rise),
        b.coord(d+picket,high,h+rise),b.coord(d,high,h+rise),post)
    }
  })
  joints(pitch,d=>{
    if(cast)return b.box('base',d,x(d),1.18,.316,1.87,.029,0x767778)
    const rise=lift(d),mid=(knee+foot)/2+rise
    // Wire fences on the EverLine hang between thin posts.
    const slim=/Mesh|Fence/.test(style)&&parapet?.3:parapet?.55:style==='lattice'?1.8:1
    b.box('base',d,x(d),mid,.16*slim,knee-foot,.103*slim,post)
    for(const s of [-1,1])b.box(style==='parapetRib'?'paint':'steel',d,x(d)+s*.087*slim,mid,.025,knee-foot,.153*slim,post)
    b.box('steel',d,x(d),foot+.04+rise,.255*slim,.09,.26*slim,0x605e57)
    if(bend)b.box('steel',d,x(d)-side*bend/2,(knee+top)/2+rise,slim<.5?.06:.185,Math.hypot(bend,top-knee),slim<.5?.05:.14,post,0,0,side*Math.atan2(bend,top-knee))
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
/** The same clump at a point of the map. */
export function grassTuft(b:Batch,x:number,y:number,z:number,height:number,tone:number,turn:number){
  if(!b.kit.has('blade'))b.kit.set('blade',new T.MeshStandardMaterial({vertexColors:true,roughness:1}))
  const width=.25+height*1.5
  b.add(tuft,'blade',new T.Matrix4().compose(new T.Vector3(x,y-.025,z),new T.Quaternion().setFromAxisAngle(new T.Vector3(0,1,0),turn),new T.Vector3(width,height,width)),tint(tone<.2?0xad9054:0x73813b,.7+.45*tone))
}
export function grassClump(b:Batch,d:number,x:number,y:number,height:number,rng:()=>number){
  if(!b.kit.has('blade'))b.kit.set('blade',new T.MeshStandardMaterial({vertexColors:true,roughness:1}))
  const width=.2+height*.81
  b.place(tuft,'blade',d,x,y-.025,width,height,width,tint(rng()<.21?0xad9054:0x73813b,.62+.49*rng()),rng()*6)
}

/** River side of the Gyeongwon Line from Yongsan to Eungbong, and the right of
 *  the single track from Byeongjeom to Seodongtan. t-geiZME6lo 171-246 s shows
 *  weeds, large trees and a mesh fence there; the ends are timed to within 60 m. */
export function scrub(c:Course,d:number,side:number){
  if(c.line?.code!=='Kc'&&c.line?.code!=='K1D')return false
  const p=c.before(d),q=c.stations[p.index+1]
  if(!q)return false
  const [from,to]=c.dir>0?[p,q]:[q,p]
  if(c.line.code==='K1D'){
    const t=(d-from.d)/(to.d-from.d)
    return from.stop.name==='병점'&&to.stop.name==='서동탄'&&t>.38&&t<.7&&side*c.layoutSign(d)*c.dir>0
  }
  return side*c.layoutSign(d)*c.dir>0&&scrubLeg(from.stop.name,to.stop.name)
}
/** Stretches of [a,z] without a surveyed wall, where the plain parapet stands. */
export function bareEdges(c:Course,a:number,z:number,side:number):[number,number][]{
  const gaps:[number,number][]=[];let from=a
  for(const r of barriers(c,a,z).filter(r=>!r.side||r.side===side).sort((p,q)=>p.first-q.first)){
    if(r.first-from>.05)gaps.push([from,Math.min(r.first,z)])
    from=Math.max(from,r.last)
  }
  if(z-from>.05)gaps.push([from,z])
  return gaps
}

export function verge(b:Batch,a:number,z:number,side:number,axis:(d:number)=>number,deck=false){
  const runs=barriers(b.course,a-3,z+3).filter(run=>!run.side||run.side===side)
  for(const run of runs)if(run.a<z&&run.z>a)
    barrier(b,{...run,a:Math.max(a,run.a),z:Math.min(z,run.z)},side,axis)
  if(deck)return runs.some(run=>run.first<=a&&run.last>=z)
  const margin=gyeonguiMargin(b.course,(a+z)/2,side)
  if(margin&&margin.kind!=='field'){
    gyeonguiBank(b,a,z,side,axis,margin)
    return true
  }
  // The Gyeonggang Line has its own scrub on the ground (bank-scrub.ts).
  if(b.course.line?.code==='Kh')return false
  // Brambles on the cut slope outside the fence. Leave access to the
  // drainage walk and avoid shrubs poking through acoustic glazing.
  // Sample in fixed slots from the same station in both directions.
  // A skipped plant must not shift all its neighbours when a section reloads.
  const c=b.course,p=c.before((a+z)/2),q=c.stations[p.index+1]
  const north=p.stop.name==='연천'&&q.stop.name==='전곡'?p:q.stop.name==='연천'&&p.stop.name==='전곡'?q:undefined
  const land=vergeLand.get(c),origin=c.dir>0?p.d:q.d
  const bank=side*c.layoutSign((a+z)/2)*c.dir
  const start=Math.min((a-origin)*c.dir,(z-origin)*c.dir)
  const wild=scrub(c,(a+z)/2,side)
  // A chain-link fence does not hide the bushes behind it.
  const hides=runs.filter(r=>!openFence.test(r.style))
  const finish=start+z-a
  if(b.kit.has('Seoul foliage'))for(let i=Math.floor(start/2.1);i*2.1<finish;i++){
    const rng=random(Math.imul(i,2654435761)+bank*981)
    const s=(i+.1+rng()*.8)*2.1,d=origin+c.dir*s
    if(d<a||d>=z||hides.some(r=>d>r.first-3&&d<r.last+3))continue
    const f=north?Math.abs(d-north.d)/(q.d-p.d):0
    // vVKWyFbRGKY 8760–8970 s. Open views across the paddies between
    // two denser patches. Cover and station fractions are estimates.
    const dense=f>.24&&f<.43||f>.8&&f<.91
    const threshold=wild?-1.1:dense?-.5:margin?.kind==='field'?.83:north?.54:.19
    if(Math.sin(s*.066+bank*3)+Math.sin(s*.31+bank)*.39<rng()*.88+threshold)continue
    const plant=(offset:number,height:number,width:number)=>{
      // Same two straight grades as the open bank in way.ts.
      const y=offset<4.8?-.48-(offset-3.06)*1.16/1.74:-1.64-(offset-4.8)*6.56/4.3
      const pt=b.coord(d,axis(d)+side*offset,y)
      const salt=rng()*4294967296
      if(land&&!land.plantingClear(pt.x,pt.z,width))return
      tree(b,pt.x,pt.y,pt.z,height,random(salt),width,true)
    }
    plant(4.43+rng()*.53,1.6+rng()*1.92,1.72+rng()*1.3)
    if((dense||wild)&&rng()<.53)plant(5.21+rng()*.64,3.2+rng()*2.3,2.5+rng()*1.5)
  }
  const rng=random(Math.floor(a*7919)+side*377)
  for(let d=a+rng();d<z;d+=(.27+rng()*.8)*(wild?.6:1)){
    const patch=(wild?.72:.49)+.26*Math.sin(d*.47+side)+.31*Math.sin(d*.124+side*2)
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
