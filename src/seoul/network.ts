import {fitSurfaceProfile} from './line1-profile.ts'
import {fitGyeonginProfile} from './gyeongin-profile.ts'
import {registerSeongsu,seongsuProfile} from './seongsu.ts'
import {gyeonginPlatform} from './gyeongin-platforms.ts'
import {yongsanProfile} from './yongsan-profile.ts'
import {joinExpressLeg} from './rail-curves.ts'
import {fitDaebang} from './daebang-profile.ts'
import {fitGuroProfile,guroLocal,guroAlignment} from './guro-profile.ts'
import {smoothstep,type Dir,type Journey,type Line,type Point,type Stop,type Network} from '../lines.ts'
import type {Track,Tracks} from '../course.ts'
import {getTrainSpec} from '../train/fleet.ts'
import {seoulLabel,stock} from './stock.ts'

import {fitSections,jungnangFork,loopStation} from './track-spacing.ts'
import {applyBooking,type Booking} from './service.ts'
import levels from './height.json' with {type:'json'}
import gates from './portals.json' with {type:'json'}
import dips from './tunnel-dips.json' with {type:'json'}
import grounds from './surface-levels.json' with {type:'json'}
import numbers from './platform-numbers.json' with {type:'json'}
// [forward, reverse] by service and station code. See docs/seoul-platform-numbers.md.
const platformNumbers:Record<string,(number|null)[]>=numbers
const portals:Record<string,number[]>=gates
// Low points of a tunnel under a valley, from scripts/seoul/tunnel-dips.mjs.
const valleys:Record<string,number[][]>=dips
// The land beside open cuts between two stations, from scripts/seoul/surface-levels.mjs.
const surfaces:Record<string,number[][]>=grounds
const heights:Record<string,number[]>=levels
// The Gyeongwon line follows the river bank, including three grade crossings.
// Estimated rail levels from the surrounding bare terrain and filmed roads.
// At Oksu allow for the lower deck beneath the separate Line 3 bridge.
const gyeongwonLevel:Record<string,number>={
  K111:18.9,K112:20.8,K113:17.9,K114:16.1,K115:16.6,K116:22.3
}
// The U Line passes over Line 1 at Hoeryong, where its platforms span the
// tracks, and again between Heungseon and Uijeongbu Jungang. Extra height of
// the viaduct leaves 7.5 m between the rails, an estimate for wires and deck.
const viaduct:Record<string,number>={U111:5.5,U117:6}
// Underground stations lie 17 m down unless set here. Jangja Lake Park has a
// hall above its platforms, and the ground there leaves no room for it at 17.
// The depth is an estimate.
const deep:Record<string,number>={'K8 808':19}
type XY=[number,number]
type Label=[code:string,name:string,en:string]
type Alignment=[number,XY[][]][]
type Route={stops:Label[],forward:XY[][],back:XY[][],sections?:string[],fast?:Alignment,limited?:Alignment,north?:Alignment,south?:Alignment}
export type Database=Record<string,Route>
export const routes:Record<string,[title:string,origin:string]>={
  K1:['경원·경인선  /  연천 ↔ 인천','서울역'],
  K1S:['경원·경부·장항선  /  연천 ↔ 신창','용산'],
  K1D:['서동탄 지선  /  의정부 ↔ 서동탄','병점'],
  K1G:['광명 셔틀  /  영등포 ↔ 광명','영등포'],
  K2:['을지로순환선','강남'],K2S:['성수 지선  /  성수 ↔ 신설동','성수'],K2D:['신정 지선  /  신도림 ↔ 까치산','신도림'],
  K3:['대화 ↔ 오금','옥수'],K4:['진접 ↔ 오이도','이촌'],
  K5:['본선  /  방화 ↔ 하남검단산','여의도'],K5M:['마천 지선  /  방화 ↔ 마천','강동'],
  K6:['응암순환 ↔ 신내','응암'],K7:['장암 ↔ 석남','자양'],K8:['별내 ↔ 모란','별내'],
  K9:['일반  /  개화 ↔ 중앙보훈병원','김포공항'],K9X:['급행  /  김포공항 ↔ 중앙보훈병원','김포공항'],
  Ka:['검단호수공원 ↔ 송도달빛축제공원','계양'],
  Kb:['검단오류 ↔ 운연','검암'],
  Kc:['문산 ↔ 지평','용산'],
  Kd:['청량리 ↔ 인천','수원'],
  Ke:['서울역 ↔ 인천공항2터미널','검암'],
  Kf:['청량리 ↔ 춘천','가평'],
  Kg:['신사 ↔ 광교','강남'],
  Kh:['판교 ↔ 여주','판교'],
  Ki:['일산 ↔ 원시','일산'],
  Kj:['발곡 ↔ 탑석','발곡'],
  Kk:['기흥 ↔ 전대·에버랜드','기흥'],
  Kl:['북한산우이 ↔ 신설동','북한산우이'],
  Km:['양촌 ↔ 김포공항','양촌'],
  Kn:['샛강 ↔ 관악산','샛강'],
  KjD:['발곡 ↔ 차량기지임시승강장','탑석'],
  Kp:['관광  /  인천공항1터미널 ↔ 용유','인천공항1터미널'],
  Ko:['운정중앙 ↔ 서울역','운정중앙'],
  KcS:['경의선  /  문산 ↔ 서울역','문산'],KcN:['문산 ↔ 임진강','문산'],KcD:['임진강 ↔ 도라산 · 체험','임진강'],
  KfG:['망우선  /  광운대 ↔ 춘천','광운대'],KoS:['수서 ↔ 동탄','수서']
}
const express=new Set('김포공항 마곡나루 가양 염창 당산 여의도 노량진 동작 고속터미널 신논현 선정릉 봉은사 종합운동장 석촌 올림픽공원 중앙보훈병원'.split(' '))
export const boardable=(key:string,name:string)=>key!=='K9X'||express.has(name)
const islands=new Set('연천 석계 서울역 종각 종로3가 종로5가 청량리 용산 구로 병점 수원 인천 천안 신창 강남 신도림 성수 대화 구파발 고속터미널 동작 사당 김포공항 여의도 신논현 올림픽공원 응암 신내 모란'.split(' '))

// The platform state anchors the tunnel tags near each end of the leg.
function openAir(line:string,code:string,name:string){
  const n=parseInt(code)
  switch(line){
    case 'K1':return !(n>=124&&n<=133)&&code!=='P144-1'
    case 'K2':return n>=209&&n<=215&&code!=='211-3'&&code!=='211-4'||n>=231&&n<=233&&!code.includes('-')||n===237
    case 'K3':return [314,316,319,335].includes(n)
    case 'K4':return n>=409&&n<=412||n===431||n>=443
    case 'K6':return n===648
    case 'K7':return [709,710,728].includes(n)
    case 'K8':return n===821
    case 'K9':return n===901
    case 'Ka':return ['계양','귤현'].includes(name)
    case 'Kb':return ['검단오류','왕길','검바위','검암','인천대공원'].includes(name)
    case 'Kc':return !['홍대입구','가좌','서강대','공덕','효창공원앞'].includes(name)
    case 'Kd':return ['청량리','왕십리','죽전'].includes(name)||/^K2(4[89]|5.|6[0-7])$/.test(code)
    case 'Ke':return ['계양','검암','청라국제도시','영종','운서'].includes(name)
    case 'Kp':case 'Kf':case 'Kj':case 'Kk':return true
    case 'Kh':return !['판교','성남','이매','초월'].includes(name)
    case 'Ki':return ['일산','풍산','백마','곡산','대곡','능곡'].includes(name)
    case 'Kg':return name==='광교'
    case 'Km':return name==='양촌'
    default:return false
  }
}
const crossings:Record<string,[number,number]>={
  '용산 노량진':[.309,.72],'강변 잠실나루':[.19,.78],'당산 합정':[.17,.71],
  '운길산 양수':[.21,.74],
  // OSM ways 634647642 / 273311554 and 634647657 / 591313380 include
  // the dry approach. Allow for spans() extending each end by 20.4 m
  // and stop short of the nearer tunnel mouth on the reverse track.
  '가평 굴봉산':[.083,.424],'옥수 압구정':[.08,.64],'이촌 동작':[.39,.89],'자양 청담':[.07,.45]
}
function trace(legs:XY[][]){
  const path:Point[]=[],distances=[0]
  let d=0
  for(const leg of legs){
    for(const [x,z] of leg){
      const p=path.at(-1)
      if(p){
        const gap=Math.hypot(x-p[0],z-p[1])
        if(gap<.01)continue
        d+=gap
      }
      path.push([x,z,d])
    }
    distances.push(d)
  }
  return {path,distances}
}
// On a closed line the selected departure is also a through platform.
// Cut the same polyline at its projected centre, retaining every bend and
// the original survey markers used for portal fractions on the two legs.
function centreLoop(path:Point[],distances:number[],markers:number[]){
  const shift=distances[0],length=markers.at(-1)!
  distances[0]=0
  if(Math.abs(shift)<1e-6)return
  const cut=shift<0?length+shift:shift
  const j=path.findIndex(p=>p[2]>=cut)
  const [x,z,a]=path[j-1],[u,v,b]=path[j],t=(cut-a)/(b-a)
  const cx=x+(u-x)*t,cz=z+(v-z)*t
  const points=[...path.slice(j,-1),...path.slice(0,j)]
  path.length=0
  path.push([cx,cz,0])
  for(const p of points){
    p[2]+=p[2]<cut?length-cut:-cut
    if(p[2]>1e-6&&p[2]<length-1e-6)path.push(p)
  }
  path.push([cx,cz,length])
  for(let i=1;i<distances.length-1;i++)distances[i]-=shift
  for(let i=0;i<markers.length;i++)markers[i]-=shift
}
// The station relation follows the outside platform roads. For a booked
// non-stop run, splice in the inner Jungang mains between the same switches
// (OSM 405047359/361). Keep the map pin and the source database unchanged.
function jungnangMain(legs:XY[][],j:number,dir:Dir){
  const main:XY[]=dir===1?
    [[8530.4,-3174.4],[8566.6,-3184.5],[8683.5,-3216.4],[8786.3,-3244.6],[8828.1,-3255.5],[8872,-3266.4]]:
    [[8873.2,-3262.4],[8829.6,-3251.5],[8787.6,-3239.8],[8684.8,-3212.1],[8567.9,-3180.4],[8531.4,-3170.8]]
  const mid=dir===1?2:3
  const west=dir===1?8505:8506.3,east=dir===1?8914.5:8915.5
  const before=legs[j-1].filter(([x])=>dir===1?x<=west:x>=east)
  const after=legs[j].filter(([x])=>dir===1?x>=east:x<=west)
  const result=legs.slice()
  result[j-1]=[...before,...main.slice(0,mid+1)]
  result[j]=[...main.slice(mid),...after]
  return result
}
function track(line:Line,dir:Dir,legs:XY[][],sections:Map<string,string>,fast:boolean,type?:string,passJungnang=false):Track{
  const labels=dir===1?line.stops:line.stops.toReversed()
  // The Yongsan–Guro shuttle is listed under all three branches. A
  // Cheongnyangni express also stops here, but on the local pair (D).
  const gyeonginRoad=fast&&line.code==='K1'||type==='일반·급행선'
  if(passJungnang)legs=jungnangMain(legs,labels.findIndex(s=>s.code==='K119'),dir)
  if(line.code==='K1G'&&dir===-1){
    // The mapped switch bends across the north end of platform 6.
    // Extend its tangent past the platform, then distribute the
    // lateral shift over the approach. Rejoin the first full-length link.
    const leg=legs[0],[[x,z],[u,v]]=leg
    const index=leg.findIndex(([a,b])=>Math.hypot(a-x,b-z)>400)
    if(index>1&&index+1<leg.length){
      const [a,b]=leg[index],[m,n]=leg[index+1]
      const initial=Math.hypot(u-x,v-z),final=Math.hypot(m-a,n-b)
      const dx=(u-x)/initial,dz=(v-z)/initial
      const straight=228,px=x+straight*dx,pz=z+straight*dz
      const length=Math.hypot(a-px,b-pz)
      const lead:XY[]=[[x,z]]
      for(let i=0;i<24;i++){
        const t=i/24,k=t*t*(3-2*t),entry=t*(1-t)**2*length,exit=t*t*(1-t)*length
        lead.push([px+k*(a-px)+entry*dx-exit*(m-a)/final,pz+k*(b-pz)+entry*dz-exit*(n-b)/final])
      }
      legs=[[...lead,...leg.slice(index)],...legs.slice(1)]
    }
  }
  const {path,distances}=trace(legs)
  // At Yeoju the mapped stop nodes are near opposite ends of the
  // island. Locate the formation centres with room for the leading cab.
  // Moving the first point changes chainage for every subsequent point.
  if(line.code==='Kh'){
    const inbound=dir===1
    const end=inbound?path.at(-1)!:path[0]
    const inner=inbound?path.at(-2)!:path[1]
    const move=inbound?15.2:-11.45
    const fraction=move/Math.hypot(inner[0]-end[0],inner[1]-end[1])
    end[0]+=fraction*(inner[0]-end[0])
    end[1]+=fraction*(inner[1]-end[1])
    for(let j=inbound?path.length-1:1;j<path.length;j++)path[j][2]-=move
    for(let j=inbound?distances.length-1:1;j<distances.length;j++)distances[j]-=move
  }
  const markers=distances.slice()
  // A stop_position at the leading end of a train is not the centre of
  // its platform. Project the shared map pin back onto each physical rail,
  // restricting the search window so a neighbouring line cannot win.
  if(line.code!=='K6'){
    for(const [index,stop] of labels.entries()){
      if((!index&&line.code!=='K2')||index===labels.length-1)continue
      const loop=index===0?markers.at(-1)!:0
      const previous=index===0?markers.at(-2)!-loop:distances[index-1]
      const target=distances[index]
      let best=Infinity
      for(let j=1;j<path.length;j++){
        const [x,z,a]=path[j-1],[u,v,b]=path[j]
        // At the loop seam the approaching rail has negative chainage.
        const wrap=loop&&a>loop/2?loop:0
        if(b-wrap<target-235||a-wrap>target+235)continue
        const t=Math.max(0,Math.min(1,((stop.x-x)*(u-x)+(stop.y-z)*(v-z))/(b-a)**2))
        const error=Math.hypot(x+(u-x)*t-stop.x,z+(v-z)*t-stop.y)
        const projected=a+t*(b-a)-wrap
        if(error<best&&error<45&&Math.abs(projected-target)<216&&projected-previous>320&&markers[index+1]-projected>320){
          best=error;distances[index]=projected
        }
      }
    }
  }
  if(line.code==='K2')centreLoop(path,distances,markers)
  if(line.code==='K1G'){
    const sindorim=labels.findIndex(s=>s.code==='140')
    if(sindorim>0&&sindorim<distances.length-1)distances[sindorim]+=85*dir
  }
  // A mountain tunnel on Gyeongchun or Gyeonggang is still a mainline
  // section. Keep the same rolling stock cap and curve advisory as outside.
  const tunnelLimit=/^K[oefh]/.test(line.code)?line.max:Math.min(80,line.max)
  const zones:Track['zones']=[],profile:Track['profile']=[],water:[number,number][]=[],surface:NonNullable<Track['surface']>=[]
  let han:Track['han']
  const outside=labels.map(s=>line.code==='KcS'&&s.name==='가좌'||type==='서울 급행'&&s.name==='서울역'||openAir(line.code.slice(0,2),s.code,s.name))
  const stops:Track['stops']=labels.map(({name},j)=>{
    const d=distances[j],i=dir===1?j:labels.length-1-j
    const [terrain,recorded,shape]=heights[line.code[1]+name]
    // The station pin is on top of the department store. Sample the open
    // yard on either side for the tracks underneath the concourse.
    const ydp=line.code.startsWith('K1')&&labels[j].code==='139'
    const river=line.code==='Kc'?gyeongwonLevel[labels[j].code]:undefined
    const oksu=river!==undefined&&labels[j].code==='K114'
    const ground=ydp?15.5:oksu?10.5:river!==undefined?Math.min(terrain,river-1.2):terrain
    const rail=type==='서울 급행'&&name==='서울역'?undefined:recorded
    const sig=sections.get(labels[j].code)?.replace(/^T+|T+$/g,'')??''
    const gyeongin=line.code==='K1'&&/^1(4[2-9]|5[0-9]|60)$/.test(labels[j].code)
    const parallel=gyeongin||line.code.startsWith('K1')&&/^P1(4[2-9]|5[0-6])$/.test(labels[j].code)
    // Normalise each cross section relative to the player's road. The
    // local and fast trains may use opposite faces of the same island.
    let siding:Track['stops'][number]['siding']
    const inner=fast&&(gyeongin||!parallel)
    // Three roads at two platforms. A middle road between two islands
    // turns trains back. At Gangdong the trains from Hanam and Macheon use
    // the two faces of one island, trains to Jangam the near face at
    // Gwangmyeongsageori, and trains to Sinnae the far face at Saejeol.
    // The platforms opposite stand against the wall.
    // Suseo is the same towards Daehwa, with the third road behind the island.
    const second=/^K[5-7]/.test(line.code),mixed=second&&['강동','광명사거리','새절'].includes(name)||line.code==='K3'&&name==='수서'
    const isle=mixed&&dir===(name==='새절'?1:-1)
    if(second&&sig==='RPRPR'||line.code==='Ka'&&['I112','I138'].includes(labels[j].code))siding='middle'
    else if(isle)siding=line.code==='K5M'||name==='새절'?'beside':'behind'
    else if(sig==='XLPLX'||name==='군포'||/^K3$/.test(line.code)&&name==='지축'&&sig==='RRPRR')siding='flank'
    else if(sig==='PLXXLP'||/^PRT+RP$/.test(sig)||gyeongin&&name==='구일')siding=inner?'bypass':'through'
    else if(gyeongin||sig.includes('SPRRPS')||sig==='RPRRPR'||sig==='RPSSPR'||sig.includes('LPXXPL')||
      /^SP.+PS$/.test(sig)||name==='수원'&&line.code.startsWith('K1'))siding=inner?'inner':'outer'
    // Gonjiam and Bubal use the centre pair, with a platform and an
    // outer siding on each side. Yeoju has one shared island.
    if(line.code==='Kh'&&(name==='곤지암'||name==='부발'))siding='inner'
    // The booked OSM ways on these lines are 3 to 9 m apart, so trains keep to
    // the middle pair and the outer faces are loops. At Handaeap the
    // two directions really are two islands apart. At Wangsimni they share
    // one island, and the other belongs to Kc.
    if((line.code==='Kd'||line.code==='Kg')&&siding==='outer'&&labels[j].code!=='K251')siding=labels[j].code==='K210'?undefined:'inner'
    // OSM 416550385/386: Seobinggo's booked tracks use the inner faces.
    // At Wangsimni 848399340 serves Kc. The next island belongs to Kd.
    const seobinggo=river!==undefined&&labels[j].code==='K112'
    const wangsimni=river!==undefined&&labels[j].code==='K116'
    if(seobinggo)siding='inner'
    if(wangsimni)siding=undefined
    // Gyeongui, Jungang and Gyeongchun trains call on the mains between two
    // islands. Only the refuge loops run round the outside (signs 2 and 3).
    if(/^K[cf]/.test(line.code)&&/SPRRPS/.test(sig))siding='inner'
    // Trains for Seoul Station keep to the middle pair here (sign 2 at Haengsin).
    if(line.code==='KcS'&&(name==='행신'||name==='강매'))siding='inner'
    // Both directions share one face-to-face island at Hoegi, beside Line 1's.
    if(/^K[cf]/.test(line.code)&&name==='회기')siding=undefined
    // Yangpyeong has two islands with the through roads between them.
    if(line.code==='Kc'&&labels[j].code==='K135')siding='outer'
    if(line.code==='K2'&&name==='성수')siding='inner'
    // Jiksan and Dujeong: the Gyeongbu main runs between two islands.
    // Every train, express or not, stops at their outer faces.
    if(line.code==='K1S'&&(name==='직산'||name==='두정'))siding='outer'
    // Line 4 calls at the inner pair of the double islands, platforms 2 and
    // 3. The booked ways are 3 to 5 m apart. Oido, where trains turn back,
    // keeps the outer roads. See docs/seoul-line34-platforms.md.
    if(line.code==='K4'&&['산본','상록수','한대앞','안산','신길온천'].includes(name))siding='inner'
    // Cheonan: Line 1 has platforms 5 and 8, the outer faces of two islands
    // 32 m apart. The Janghang line uses the inner faces.
    if(line.code==='K1S'&&name==='천안')siding='outer'
    // Osan, Seojeongni, Pyeongtaek and Seonghwan: the booked roads are the
    // inner faces of the high islands, with low ones for the Gyeongbu line
    // in between. Hwaseo has two Gyeongbu roads around a disused platform.
    if(line.code==='K1S'&&['P160','P163','P165','P166'].includes(labels[j].code)||
      line.code.startsWith('K1')&&labels[j].code==='P154')siding='through'
    // Two islands north of Changdong. The booked OSM ways are 4 to 7 m apart,
    // so trains use the middle pair, platforms 2 and 3. The outer faces belong
    // to loops. Uijeongbu differs: its main roads are platform 1, the outer
    // face for Incheon, and platform 3, the inner face for Soyosan.
    if(line.code.startsWith('K1')&&['101','103','104','105','107','113','116'].includes(labels[j].code))siding='inner'
    // Baebang, Onyangoncheon and Sinchang: the same layout, with doors on
    // platforms 2 and 3 only.
    if(line.code==='K1S'&&['P174','P176','P177'].includes(labels[j].code))siding='inner'
    // Asan: Line 1 has platforms 1 and 4, the outer faces of two islands. The
    // Janghang line uses the inner faces.
    if(line.code==='K1S'&&labels[j].code==='P172')siding='outer'
    if(line.code.startsWith('K1')&&name==='의정부')siding=dir===1?'outer':'inner'
    // Hoegi: Line 1 has an island of its own, west of the Gyeongui–Jungang one.
    if(line.code.startsWith('K1')&&name==='회기')siding=undefined
    const jungnang=labels[j].code==='K119'
    if(jungnang)siding=passJungnang?'bypass':'through'
    const jangam=line.code==='K7'&&labels[j].code==='709'
    // One road ends at one platform inside the depot hall at Sinnae.
    const sinnae=line.code==='K6'&&labels[j].code==='648'
    // One road and one platform on its north side (#29543, #4934, #31404).
    const uncheon=line.code==='KcN'&&labels[j].code==='K336'
    const dobongsan=line.code==='K7'&&labels[j].code==='710'
    const terminal=line.code==='Ke'&&['A10','A11'].includes(labels[j].code)
    // At Gimpo Airport the two operators share an island on each level.
    // B3 serves central Seoul and B4 serves Gaehwa and Incheon Airport.
    const nine=line.code.startsWith('K9')
    const gimpo=nine&&labels[j].code==='902'||line.code==='Ke'&&labels[j].code==='A05'
    const upper=nine?dir===1:dir===-1
    const eungbong=river!==undefined&&labels[j].code==='K115'
    // Phases 1 and 2 of Line 9 were built for eight cars. Station drawings
    // (KONEPS 20240909598, file 15: A-411, 501, 711 and 803) dimension
    // 165 m, centred on the stop. Phase 3 is fitted out for six cars only.
    // Gaehwa's platform is offset from its stop, see platformReach. Both
    // operators' gates at Gimpo Airport run from X00 to X22, 22 bays of
    // 7.5 m (A-102 and A-103). The Gyeonggang line was built for six cars
    // but runs four: cab video y1SC3C0GhiI shows some 40 m of platform ahead
    // of the stopped train at Chowol. Take the open stations' mapped 144 m.
    // Shinbundang's first section has eight-car platforms for its six-car
    // trains. Cab video te6Zs1Dt26g (276, 408, 546 and 1119 s) shows about a
    // car's length of them ahead. Those from Migeum on end with the train.
    const eightCars=gimpo||nine&&+labels[j].code>=903&&+labels[j].code<=930||
      line.code==='Kg'&&['D07','D08','D09','D11'].includes(labels[j].code)
    const platformLength=seobinggo?206:wangsimni?230:eungbong?240:oksu?220:eightCars?165:
      line.code==='Kh'&&!outside[j]?144:undefined
    if(jangam||sinnae||uncheon||dobongsan||terminal||gimpo)siding=undefined
    // Yongsan 3/4 and 5/6 face outwards from their respective track
    // pairs. Platforms 2–3 and 4–5 share islands, 6 has its own side.
    const yongsan=name==='용산'&&line.code.startsWith('K1')&&type!=='서울 급행'
    // The Sinjeong branch has a side platform of its own above the loop.
    // Only Line 1 has an island at Cheongnyangni.
    const cheongnyangni=/^K[cf]/.test(line.code)&&name==='청량리'
    // Platforms 2 and 3 share one wide deck there. The other pair of
    // tracks and the side platform beyond are in stations/neighbour.ts.
    const aeroDmc=/^KcS?$/.test(line.code)&&(name==='한국항공대'||name==='디지털미디어시티')
    // Line 6 turns back over a one-way loop. Its five stations have one
    // track and one platform, on the left only at Bulgwang and Dokbawi.
    const looped=line.code==='K6'&&loopStation(labels[j].code)
    const leftDoors=looped&&['612','613'].includes(labels[j].code)
    // Kwangwoon University: trains for Seoul share the island 2/3 (OSM
    // 624711397 and 425545580). Those from Seoul stop at side platform 1.
    // Hankuk Univ. of Foreign Studies has the same plan (#26741, #790).
    const gwangun=(name==='광운대'||name==='외대앞')&&line.code.startsWith('K1')&&dir===1
    // PRRPS: Sinnonhyeon's third track lies behind the Gaehwa-bound platform.
    // The map draws one island at Sinjung-dong and Bucheon City Hall, but
    // photos show a wall opposite the doors with signs for both directions.
    const walled=line.code==='K7'&&['754','755'].includes(labels[j].code)
    const island=line.code==='K2D'&&name==='신도림'||jangam||dobongsan||walled||yongsan||cheongnyangni||looped||siding==='behind'||mixed&&!isle||nine&&labels[j].code==='925'?false:gwangun||line.code==='KcS'&&name==='가좌'||wangsimni||line.code==='Kd'&&labels[j].code==='K210'||terminal||line.code==='Kh'&&name==='여주'||line.code==='Kk'&&name==='기흥'||line.code.startsWith('K1')&&(name==='남영'||name==='용산'||name==='회기')?true:siding?['outer','flank','middle','beside'].includes(siding):
      shape!==undefined?shape===1:sig==='RPR'||sig==='LPL'||sig==='RPPR'?true:sig==='PRRP'?false:line.code==='Kp'?labels[j].code==='101':line.code==='Km'?name==='구래':islands.has(name)||line.code==='Ka'&&['I116','I129','I132'].includes(labels[j].code)
    const tunnel=outside[j]?0:1
    const limit=outside[j]?line.max:tunnelLimit
    const next=labels[j+1]
    if(!j)zones.push([0,tunnel,limit])
    if(next){
      const gap=distances[j+1]-d
      const f=crossings[name+' '+next.name],r=crossings[next.name+' '+name]
      if(line.code.startsWith('K1')&&[name,next.name].includes('용산')&&[name,next.name].includes('노량진')){
        // OSM bridge endpoints. Platform stop_position nodes sit at opposite
        // ends of the platforms so fixed interstation fractions miss by >300 m.
        const from=dir===1?d:distances[j+1],to=dir===1?distances[j+1]:d
        const nearest=(x:number,z:number)=>{
          let best=Infinity,at=0
          for(const [u,v,s] of path){
            if(s<d||s>d+gap)continue
            const r=(u-x)**2+(v-z)**2
            if(r<best){best=r;at=s}
          }
          return at
        }
        const north=nearest(-1908,4695),south=nearest(-2640,5530)
        const at=path.find(p=>p[2]===north)!
        // The service label alone cannot distinguish the Gyeongbu and
        // Gyeongin expresses. Read which of the six rails the path uses.
        const road=at[0]<-1915?'main':at[0]>-1903?'express':'local'
        han={north,south,yongsan:from,noryangjin:to,road}
        water.push([Math.min(north,south),Math.max(north,south)])
      }else if(f||r){
        const [a,b]=f??[1-r[1],1-r[0]]
        water.push([d+gap*a,d+gap*b])
      }
      // Use the original leg endpoints for the survey fractions. Moving
      // a train's stop to the platform centre must not move tunnel mouths.
      let marks=portals[[line.code==='K9X'?'K9':line.code,labels[j].code,next.code].join(' ')]
      // The Choweol tunnel tag ends at the station building, before
      // the covered platforms. Cab views 8604 to 8606 show daylight right behind
      // the eastern end of the platforms, about 75 m from the stop.
      if(line.code==='Kh'&&marks){
        if(name==='초월')marks=next.name==='경기광주'?[1,...marks.slice(2)]:[1,.0054,...marks.slice(1)]
        if(next.name==='초월')marks=name==='경기광주'?marks.slice(0,-1):[...marks,.9742]
      }
      // The bores beside Sinchon reach the platform ends on the road to Seoul
      // Station. Daylight is kept along the platforms, as on the other road.
      if(line.code==='KcS'&&marks){
        if(labels[j].code==='P314'&&marks[0]===1)marks=[0,0,...marks.slice(1)]
        if(next.code==='P314'&&marks.length%2===0)marks=marks.slice(0,-1)
      }
      const endState=outside[j+1]?0:1
      if(marks&&marks[0]===tunnel&&(tunnel^((marks.length-1)%2))===endState){
        const clearance=line.train.length*line.train.count/2+18
        const points=marks.slice(1).map(u=>markers[j]+(markers[j+1]-markers[j])*u)
        const retained:number[]=[]
        for(const p of points){
          const x=Math.min(d+gap-clearance,Math.max(d+clearance,p))
          if(retained.length&&x-retained.at(-1)!<68)retained.pop()
          else retained.push(x)
        }
        let state:0|1=tunnel
        for(const p of retained){
          state=state===0?1:0
          zones.push([p,state,state?tunnelLimit:line.max])
        }
      }else if(outside[j]!==outside[j+1]){
        const ratio=f||r?(outside[j]?.73:.27):.5
        zones.push([d+gap*ratio,outside[j+1]?0:1,outside[j+1]?line.max:tunnelLimit])
      }
    }
    const gwangmyeong=line.code==='K1G'&&labels[j].code==='P144-1'
    const altitude=gimpo?ground-(upper?29.9:36.8):ydp?16:rail??river??ground+(gwangmyeong?-13:name==='초월'?-4.8:outside[j]?6.5+(line.code.startsWith('Kj')?viaduct[labels[j].code]??0:0):line.code[1]==='o'?-45:-(deep[line.code+' '+labels[j].code]??17))
    profile.push([d,altitude,platformLength?platformLength/2+4:ydp?400:gwangmyeong?300:jungnang?105:line.train.length*line.train.count/2+9])
    if(line.code==='Kc'&&next&&[labels[j].code,next.code].includes('K110')&&[labels[j].code,next.code].includes('K111')){
      // The Baekbin crossing (nodes 4077492290 and 4077486488) sits
      // below Hangang-daero, rather than up on the station embankment.
      profile.push([labels[j].code==='K110'?d+648:distances[j+1]-655,17.4,12])
    }
    // Both routes occupy the same deck up to the Mangwoo crossover
    // (OSM 404546101). The intermediate rail height is an estimate.
    if(next&&(jungnang&&next.code==='K120'||labels[j].code==='K120'&&next.code==='K119')){
      profile.push([jungnang?d+jungnangFork:distances[j+1]-jungnangFork,30.3,0])
    }
    if(next&&line.code==='Ke'){
      // Heights are estimates. Distances are measured from the same station
      // on either track. spans() adds another 20.4 m at each abutment.
      const approach=(station:string,start:number,end:number,levels:number[][])=>{
        const forward=name===station,origin=forward?d:distances[j+1]
        const at=(u:number)=>origin+(forward?u:-u)
        const a=at(start+20.4),b=at(end-20.4)
        water.push([Math.min(a,b),Math.max(a,b)])
        for(const [u,y] of forward?levels:levels.reverse())profile.push([at(u),y,0])
      }
      const pair=[name,next.name]
      if(pair.includes('마곡나루')&&pair.includes('디지털미디어시티')){
        // OSM 484898237 / 484898240. The south portal is 382 m past
        // the abutment. Leave the short covered section at Susaek intact.
        approach('마곡나루',1397,3801,[[1016,7],[1400,16],[1870,22],[2600,22],[3800,19],
          [5150,18],[5810,13],[6850,8]])
      }
      if(pair.includes('청라국제도시')&&pair.includes('영종')){
        approach('청라국제도시',1670,6090,[[1670,21],[3650,39],[4200,39],[6090,24]])
      }
    }
    // The Mangu line keeps to the street from Gwangun University to the
    // Jungnangcheon embankment, then runs above the roofs to Sangbong (window
    // view DRWXtPhUCZU 00:30–06:30). Heights are estimates from those views
    // and the 64 m DEM. Distances are from Gwangun University.
    if(next&&line.code==='KfG'&&[name,next.name].includes('광운대')&&[name,next.name].includes('상봉')){
      const levels=[[1350,24.9],[2350,24.2],[2760,28.3],[3450,29.4]]
      const south=name==='광운대'
      for(const [u,y] of south?levels:levels.reverse())profile.push([south?d+u:distances[j+1]-u,y,0])
    }
    // Approximate low points between the published station elevations.
    if(next&&line.code==='K8'&&[name,next.name].includes('장자호수공원')&&[name,next.name].includes('암사역사공원')){
      profile.push([(d+distances[j+1])/2,-22,0])
    }
    if(next&&line.code.startsWith('K5')){
      const pair=[name,next.name]
      if(pair.includes('마포')&&pair.includes('여의나루'))profile.push([(d+distances[j+1])/2,-30,0])
      if(pair.includes('천호')&&pair.includes('광나루'))profile.push([(d+distances[j+1])/2,-24,0])
    }
    if(next)for(const [u,y] of valleys[[line.code==='K9X'?'K9':line.code,labels[j].code,next.code].join(' ')]??[]){
      profile.push([d+(distances[j+1]-d)*u,y,0])
    }
    const levels=next&&surfaces[[line.code==='K9X'?'K9':line.code,labels[j].code,next.code].join(' ')]
    if(levels)surface.push(levels.map(([u,y])=>[d+(distances[j+1]-d)*u,y]))
    const noryangjin=name==='노량진'&&line.code.startsWith('K1')
    const gyeonginFast=noryangjin&&gyeonginRoad
    // OSM 623814229/228, side platforms 1 and 2, approximately 210 × 4.4 m.
    const ydpPlatform=line.code==='K1G'?5:type==='서울 급행'?(dir===1?8:5):gyeonginRoad?(dir===1?4:3):(dir===1?2:1)
    const id=labels[j].code
    const expressPair=line.code==='K1S'&&type==='서울 급행'&&(id==='P144'||id==='P153')
    const signed=expressPair?(dir===1?2:3):platformNumbers[line.code+' '+id]?.[dir===1?0:1]
    const platform=ydp?ydpPlatform:gwangmyeong?(dir===1?5:6):jangam||sinnae||uncheon?1:jungnang||terminal&&labels[j].code==='A10'?(dir===1?1:2):
      line.code==='Kh'&&name==='부발'?(dir===1?3:2):noryangjin?(gyeonginFast?1:4)+(dir===1?0:1):
      name==='용산'&&line.code.startsWith('K1')?(gyeonginRoad?3:5)+(dir===1?0:1):
      line.code==='Kc'&&signed!==undefined?signed:river!==undefined||name==='용산'&&line.code==='Kc'||name==='남영'?dir===1?1:2:signed??(dir===1?2:1)
    const sindorim=line.code.startsWith('K1')&&labels[j].code==='140'&&type!=='서울 급행'
    const innerPair=gyeonginRoad||line.code==='K1G'
    const face=line.code==='K1'?gyeonginPlatform(labels[j].code,dir,fast,type==='구로 착발'):undefined
    // Geumjeong shares a platform by direction: Line 4 outside, Line 1
    // inside. Seoul expresses use the centre bypass, without these faces.
    if(name==='금정'&&type!=='서울 급행'){
      const outer=line.code==='K4'
      return {i,d,parallel,platformLength,src:i,side:(outer?1:-1) as Dir,layout:'twin' as const,
        ground,railZ:rail,platformDepth:ground-altitude,width:7.5,platform:String(outer?(dir===1?4:1):(dir===1?3:2))}
    }
    if(nine&&labels[j].code==='907')return {i,d,src:i,platformLength,siding,side:(inner?-1:1) as Dir,
      layout:'twin' as const,width:6.15,ground,platformDepth:ground-altitude,platform:String(platform)}
    // Behind the columns there is room for the escalators and a second aisle
    // (photographs of these nine stations). Estimated from the 1.3 m columns.
    const wideShin=line.code==='Kg'&&/^D(0[7-9]|1[014-7])$/.test(id)
    if(gimpo)return {i,d,src:i,platformLength,side:(nine?-dir:dir) as Dir,layout:'stacked' as const,
      level:upper?'B3':'B4',ground,platformDepth:ground-altitude,width:18,platform:String(dir===1?2:1)}
    return {i,d,siding,parallel,platformLength,src:i,side:(sindorim?(dir<0&&!innerPair?-1:1):ydp?(line.code==='K1G'?dir:-1):jangam||uncheon?dir:sinnae?-dir:leftDoors||island||gyeonginFast&&dir===-1?1:-1) as Dir,
      layout:jangam||sinnae||uncheon||looped?'stacked' as const:island?'island' as const:'side' as const,
      ground,railZ:rail,platformDepth:ground-altitude,platform:String(sindorim?(innerPair?3:1)+(dir===1?1:0):platform),
      width:oksu?7.1:line.code==='K3'&&name==='옥수'?4.1:seobinggo?6.5:eungbong?5.1:river!==undefined&&name==='한남'?4.1:jangam?3.2:sinnae?4.4:looped?5:jungnang?4.4:yongsan?8.7:line.code.startsWith('Kf')&&(name==='상봉'||name==='춘천')?10.8:/^K[cf]/.test(line.code)&&name==='회기'?9.3:line.code==='KcS'&&name==='가좌'?7.5:cheongnyangni||aeroDmc?7.7:line.code==='Kc'&&name==='지평'?6.2:line.code==='K3'&&(name==='충무로'||name==='교대')||line.code==='K4'&&name==='사당'?11.4:line.code==='Kp'&&island?10:line.code==='K1S'&&['P169','P172'].includes(labels[j].code)?11.4:line.code==='K1S'&&['P160','P163','P165','P166'].includes(labels[j].code)?8:line.code==='Ke'&&labels[j].code==='A072'?7:line.code==='Ke'&&['A02','A03','A09'].includes(labels[j].code)?7.5:island||siding==='behind'||siding==='inner'&&(line.code==='Kd'||line.code==='Kg'||line.code.startsWith('K1')&&!gyeongin)?9:wideShin?7.7:line.code.startsWith('K9')?({'903':6.4,'904':6.4,'912':6.4,'915':6.8,'909':6.6,'917':6.8,'927':7.2,'929':7.2,'930':7.2} as Record<string,number>)[labels[j].code]??5.8:5.8,...face}
  })
  if(line.code==='K2'||line.code==='K2S')seongsuProfile(profile,stops,labels,dir,line.code==='K2S')
  if(line.code==='Kc')yongsanProfile(profile,labels,distances,path)
  if(line.code.startsWith('K1'))fitDaebang(line,dir,stops,{profile,zones,path},type==='서울 급행')
  if(line.code.startsWith('K1'))fitGuroProfile(line,dir,stops,profile,fast,type)
  if(line.code==='K1')fitGyeonginProfile(line,stops,profile)
  const land=fitSurfaceProfile(line,stops,profile)
  // Bound the slope of the eased curve, excluding both flat platform halves.
  // Clamp only the estimate used for rendering, retaining published railZ.
  const cap=/^K[14c-io]/.test(line.code)?.02998:.03498
  for(const step of [1,-1]){
    for(let i=step===1?1:profile.length-2;profile[i];i+=step){
      const a=profile[i-step],b=profile[i]
      const run=Math.abs(b[0]-a[0])-b[2]-a[2]
      const rise=cap*(run-Math.min(70,run*.145))
      b[1]=Math.min(b[1],a[1]+rise)
    }
  }
  const fitted=new Map(profile.map(([d,alt])=>[d,alt]))
  for(const s of stops)s.platformDepth=s.ground!-fitted.get(s.d)!
  const fourth=line.code==='K4'
  const opposite=/^K[1c-io]/.test(line.code)||fourth&&dir===-1?1:-1
  const crossing=fourth?labels.findIndex(s=>s.name==='남태령'):-1
  const changeAt=fourth?(distances[crossing]+distances[crossing+dir])/2:undefined
  return {path,stops,zones,profile,surface,water,opposite,changeAt,han,...(land&&{ground:land})}
}
const rotate=<T>(list:T[],start:number)=>[...list.slice(start),...list.slice(0,start)]
function prepare(db:Database,key:string,start:number,dir:Dir,booking?:Booking):Route{
  const base=db[key==='K9X'?'K9':key]
  if(guroLocal(booking)){
    const route=guroAlignment(base)
    // The full course still includes the express lead at Yongsan.
    route.forward=joinExpressLeg(route.forward,base.fast![0][0])
    return route
  }
  const type=booking?.run[1]
  const fast=key==='K9X'||!!type&&type!=='일반'
  const alignment=type==='경원 급행'?base.north:type==='서울 급행'?base.limited:
    key==='Kd'&&booking?.run[4].some(row=>base.stops[row[0]][1]==='오이도')?base.south:base.fast
  function merge(legs:XY[][],j:number){
    if(type==='일반·급행선'&&(key==='K1D'||key==='K1S')){
      // OSM 16534787/8. This short working is the very same train as
      // on K1. Its B/A rails terminate at Guro, before the lines diverge.
      const y=base.stops.findIndex(([id])=>id==='135')
      const g=base.stops.findIndex(([id])=>id==='141')
      const count=g-y,fast=db.K1.fast![j][1]
      const shared=j?fast.slice(-count):fast.slice(0,count)
      const result=legs.slice()
      result.splice(j?legs.length-g:y,count,...shared)
      // Guro's northbound marker is at the leading end of the train.
      // Retain the full platform behind it. Taper the unused continuation
      // to the selected branch only beyond the edge of the yard.
      const index=j?legs.length-g-1:g
      const [x,z]=j?legs[index].at(-1)!:legs[index][0]
      const [u,v]=j?shared[0][0]:shared.at(-1)!.at(-1)!
      const end=(j?fast.at(-count-1)!:fast[count]).filter(([a,b])=>Math.hypot(a-u,b-v)<240)
      const beyond=legs[index].filter(([a,b])=>Math.hypot(a-x,b-z)>=240).map<XY>(([a,b])=>{
        const f=1-smoothstep(240,720,Math.hypot(a-x,b-z))
        return [a+f*(u-x),b+f*(v-z)]
      })
      result[index]=j?[...beyond,...end]:[...end,...beyond]
      return j?result:joinExpressLeg(result,y)
    }
    if(!alignment)return legs
    const [first,express]=alignment[j]
    return joinExpressLeg([...legs.slice(0,first),...express,...legs.slice(first+express.length)],first)
  }
  if(key==='K9X'){
    const {stops,forward,back}=base
    return {stops:stops.slice(1),forward:merge(forward,0).slice(1),back:merge(back,1).slice(0,-1)}
  }
  const {stops,forward,back}=db[key]
  if(key==='K2'){
    const order=rotate(stops.slice(0,-1),start)
    return {stops:[...order,order[0]],forward:rotate(forward,start),back:rotate(back,back.length-start)}
  }
  if(key==='K6'){
    // A westbound train joins the one-way loop at Eungam. The simulator
    // indexes the return track in reverse, including the second Eungam visit.
    const loop=forward.slice(0,6)
    const reverse=loop.toReversed().map(points=>points.toReversed())
    return dir===1?{stops,forward,back:[...back,...reverse]}:
      {stops:[...stops.slice(0,7).toReversed(),...stops.slice(7)],forward:[...reverse,...forward.slice(6)],back:[...back,...loop]}
  }
  if(key==='K1'&&stops.at(-1)?.[0]==='161'){
    // Incheon. The inbound marker is at the leading cab, while the
    // outbound marker predates the platform 2 extension. Keep the two
    // terminal roads parallel using the last tangent of platform 1.
    const f=fast?merge(forward,0):forward.slice()
    const r=fast?merge(back,1):back.slice()
    const leg=f.at(-1)!,[x,z]=leg.at(-1)!,[u,v]=leg.at(-2)!
    const length=Math.hypot(x-u,z-v)
    const dx=(x-u)/length,dz=(z-v)/length
    const [a,b]=r[0][0]
    f[f.length-1]=[...leg.slice(0,-1),[x-dx*100,z-dz*100]]
    r[0]=[[a+dx*80,b+dz*80],...r[0]]
    return {stops,forward:f,back:r}
  }
  return fast?{stops,forward:merge(forward,0),back:merge(back,1)}:base
}
function buildLine(key:string,route:Route):Line{
  const label=seoulLabel(key),n=key.slice(0,2)
  const train=getTrainSpec(key)
  const {path,distances}=trace(route.forward)
  const stops:Stop[]=route.stops.map(([code,name,en],i)=>{
    const [x,y]=i?route.forward[i-1].at(-1)!:route.forward[0][0]
    // Directional stop markers are often at opposite ends of a platform.
    // Centre the selectable map pin between them without moving either rail.
    const [u,v]=i?route.back.at(-i)![0]:route.back.at(-1)!.at(-1)!
    return {name,en,code,x:(x+u)/2,y:(y+v)/2,d:distances[i]}
  })
  return {...label,stops,path,code:key,train,model:train.series+(n==='Kp'?'':'호대'),max:n==='Ko'?180:n==='Kp'?40:/^K[efh]/.test(n)?110:/^K[1c-io]/.test(n)?100:n==='K4'?90:n==='Kj'?70:80,
    color:stock[n][2],ink:'#fff',accel:3,brake:3.5,length:stops.at(-1)!.d,home:stops.findIndex(s=>s.name===routes[key][1])}
}
export function seoulNetwork(db:Database):Network{
  return Object.fromEntries(Object.keys(routes).map(k=>[k,buildLine(k,prepare(db,k,0,1))]))
}
// Names shared by physically separate stations must not link their lines.
// Through services and branch variants share the same passenger line.
function connect(db:Database,line:Line){
  const interchange=(s:string)=>s==='총신대입구'?'이수':s
  const links=new Map<string,Set<string>>()
  for(const [key,route] of Object.entries(db)){
    const code=key.slice(0,2)
    if(code===line.code.slice(0,2)||code==='Kp')continue
    for(const [,name] of route.stops){
      if(name==='양평'||name==='신촌')continue
      const id=interchange(name)
      let lines=links.get(id)
      if(!lines)links.set(id,lines=new Set())
      lines.add(code)
    }
  }
  for(const stop of line.stops)stop.transfers=Array.from(links.get(interchange(stop.name))??[])
}

export function departure(db:Database,key:string,start:number,dir:Dir,booking?:Booking,vehicle?:string):{plan:Journey,tracks:Tracks}{
  const index=start
  const fast=!!booking&&!['일반','경원 급행'].includes(booking.run[1])
  const route=prepare(db,key,start,dir,booking),line=buildLine(key,route)
  connect(db,line)
  if(key.startsWith('K1')){
    line.train=getTrainSpec(key,vehicle)
    line.model=line.train.series+'호대 · '+line.train.number
  }
  if(key==='K2')start=dir===1?0:line.stops.length-1
  const stopIndices=key==='K9X'?line.stops.flatMap((s,i)=>express.has(s.name)?[i]:[]):undefined
  const plan:Journey={line,start,dir,stopIndices}
  const base=db[key==='K9X'?'K9':key]
  const sections=new Map(base.stops.map(([id],i)=>[id,base.sections?.[i]??'']))
  const type=guroLocal(booking)?'구로 착발':booking?.run[1]
  if(key==='Ke'&&type==='직통'){
    line.train=getTrainSpec('KeX')
    line.model='1000호대 직통'
  }
  const inner=fast||key==='K9X'
  // Some Gyeongui–Jungang expresses call at Jungnang. Use the actual
  // pass flag, not the service label, to select the platform or main.
  const pass=booking?.run[4].some(([i,arrival],j)=>j>0&&!arrival&&line.stops[i]?.code==='K119')
  const tracks:Tracks={[key]:[track(line,1,route.forward,sections,inner,type,pass),track(line,-1,route.back,sections,inner,type,pass)]}
  fitSections(key,line.stops,route.forward,route.back,tracks[key])
  if(key==='K2'||key==='K2S')registerSeongsu(db,tracks[key],departure)
  if(booking)applyBooking(plan,tracks[key][dir===1?0:1],booking,index)
  return {plan,tracks}
}
