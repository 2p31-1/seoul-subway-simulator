import type {Line,Stop} from '../lines.ts'
import type {Platform} from '../course.ts'
import {refaced} from './platform-finish.ts'
import {airportMark,renewed,stationFont} from './koreanSigns.ts'
import {readings} from './signReadings.ts'
import {columnSheet} from './stations/column-sheet.ts'
import {linePlaque} from './stations/line-plaques.ts'
import {metroPillar} from './stations/metro-pillar.ts'
import {secondPhase} from './platform-finish.ts'
import {elevatedPlaque} from './stations/line2-signs.ts'
import {expressPlaque,islandPlate} from './stations/express-plaques.ts'

export type Ctx=CanvasRenderingContext2D
export type Panel={
  /** Metres from the middle of the name board up to the middle of this picture. */
  lift?:number;
  /** Middle of the board above the rails on tunnel walls, 2.49 when absent. */
  at?:number
  width:number,height:number,px:number,py:number,edge?:number
  bands?:[height:number,width:number,color:number][]
  enamel?:boolean
  /** The sheet follows a wide round column. Its width comes from the radius. */
  bend?:boolean
  panels?:[height:number,panelsPerBay:number,color:number]
  /** Every other column of panels has this colour. */
  stripe?:number
  paint:(p:Ctx,side:number,prev?:Stop,next?:Stop)=>void
}
export const ink='#1c2025',white='#fafaf7'
export function text(p:Ctx,t:string,x:number,y:number,size:number,w:number,color=ink,weight=600,rail=false){
  p.fillStyle=color;p.font=weight+' '+size+'px '+stationFont(rail,t)
  p.textAlign='center';p.textBaseline='middle';p.fillText(t,x,y,w)
}
export function arrow(p:Ctx,x:number,y:number,side:number,size:number,color:string){
  p.save();p.translate(x,y);p.scale(side*size/50,size/50);p.fillStyle=color
  p.fill(new Path2D('M-25 -2H17L0 -19L3 -22L25 0L3 22L0 19L17 2H-25Z'));p.restore()
}
export function pill(p:Ctx,x:number,y:number,w:number,h:number,r:number,color:string){
  p.fillStyle=color;p.beginPath();p.roundRect(x,y,w,h,r);p.fill()
}

// Commons, 20250703 인천1호선 부평역 역명판. The large blank skirt is part
// of the floor-standing panel. Only the middle arrow changes direction. The
// same panel stands at every station of 1999 from Bakchon to Dongmak.
const incheonPanel=(stop:Stop)=>(p:Ctx,side:number,prev?:Stop,next?:Stop)=>{
  const g=p.createLinearGradient(0,0,0,1024),sub=stop.code==='I120'?46:0
  g.addColorStop(0,'#272d39');g.addColorStop(.42,'#515764');g.addColorStop(1,'#363c49')
  p.fillStyle=g;p.fillRect(0,0,512,1024)
  p.fillStyle='#71a5d6';p.fillRect(0,0,512,35);p.fillRect(0,454,512,14)
  text(p,stop.code,256,118,37,80,'#cedff4')
  text(p,stop.name,256,208,82,stop.name.length>2?424:214,white)
  if(sub)text(p,'(부평힘찬병원)',256,302,36,299,white,500)
  text(p,stop.en,256,304+sub,34,sub?244:420,white,500)
  text(p,readings[stop.name]??'',256,346+sub,21,sub?227:400,white,500)
  if(next)arrow(p,256,544,side,52,white)
  for(const [other,o] of [[prev,-side],[next,side]] as const){
    if(!other)continue
    const x=256+o*154,c=other===next?white:'#9a9da1'
    text(p,other.name,x,533,29,137,c);text(p,other.en,x,565,15,147,c,500)
  }
}

// Commons, Q20823454 Geomdan Oryu A01, Q20823455 Wangil A01, Q208234780
// Incheon Grand Park A01 and Q20823481 Unyeon A02. The four photographed
// stations of Incheon Line 2 share this board, underground Unyeon included.
// The chevrons stand beside the next stop.
const incheonOrange=(stop:Stop)=>(p:Ctx,side:number,prev?:Stop,next?:Stop)=>{
  p.fillStyle='#e5861f';p.fillRect(0,0,1044,588)
  p.fillStyle='#b9b7ae';p.fillRect(30,30,984,528)
  p.fillStyle='#35383b';p.fillRect(33,33,978,522)
  const wide=stop.name.length>2?stop.name:stop.name.split('').join(' ')
  text(p,wide,540,136,102,560,white,700)
  const left=540-Math.min(560,p.measureText(wide).width)/2-22
  p.textAlign='right';p.font='600 44px '+stationFont(false,'I');p.fillStyle='#f08a24'
  p.fillText(stop.code.replace(/^I/,'I '),left,108,120)
  text(p,stop.en,522,226,54,640,white,600)
  text(p,readings[stop.name]??'',522,290,36,640,white,500)
  p.fillStyle='#c9c9c4';p.fillRect(100,341,844,5);p.fillRect(519,356,5,160)
  if(next){
    const x=522+side*395
    p.lineWidth=10;p.lineCap='butt';p.lineJoin='miter'
    for(const [i,c] of ['#f08a24',white].entries()){
      const u=x-side*i*26
      p.strokeStyle=c;p.beginPath();p.moveTo(u-side*17,400);p.lineTo(u+side*17,434);p.lineTo(u-side*17,468);p.stroke()
    }
  }
  for(const [other,o] of [[prev,-side],[next,side]] as const){
    const x=522+o*(o===side?196:216),c=o===side?white:'#8f9294'
    if(other){
      text(p,other.name,x,394,43,270,c);text(p,other.en,x,440,30,270,c,500)
      text(p,readings[other.name]??'',x,481,23,270,c,500)
    }else if(o!==side){
      text(p,'당역종착',x,394,43,270,c);text(p,'Terminal Station',x,440,30,270,c,500)
      text(p,'终点站   終着駅',x,481,23,270,c,500)
    }
  }
}

// Platform photographs of Gyeyang (digmon2001, 223925333863) and Gyulhyeon.
// Only the pale blue strip at the head carries the line colour.
const incheonBlue=(stop:Stop)=>(p:Ctx,side:number,prev?:Stop,next?:Stop)=>{
  p.fillStyle='#45404a';p.fillRect(0,0,816,600)
  p.fillStyle='#8fb4e4';p.fillRect(0,0,816,54)
  text(p,stop.code,408,128,40,200,'#d6d8dc',500)
  text(p,stop.name,408,216,88,600,white,700)
  text(p,stop.en,408,294,43,640,white,500)
  text(p,readings[stop.name]??'',408,347,32,600,white,500)
  p.fillStyle='#8a868d';p.fillRect(18,414,780,3)
  if(next){
    p.save();p.translate(408,498);p.scale(side,1);p.strokeStyle=white;p.lineWidth=7
    p.beginPath();p.moveTo(-34,0);p.lineTo(34,0);p.moveTo(4,-30);p.lineTo(34,0);p.lineTo(4,30);p.stroke();p.restore()
  }
  for(const [other,o] of [[prev,-side],[next,side]] as const){
    if(!other)continue
    const x=408+o*226,c=o===side?white:'#85818a'
    text(p,other.name,x,490,40,300,c);text(p,other.en,x,534,22,300,c,500)
  }
}

// Gyulhyeon keeps an older upright board on the columns between the tracks
// (Naver blog gtree5115 224476551895). It faces the platform across the track, so its
// arrows run the other way from those on the wall behind the passengers.
const incheonGreen=(stop:Stop)=>(p:Ctx,wall:number,prev?:Stop,next?:Stop)=>{
  const side=-wall
  p.fillStyle='#8fc48a';p.fillRect(0,0,400,800)
  p.fillStyle='#2f8a41';p.beginPath();p.ellipse(200,262,256,218,0,0,7);p.fill();p.fillRect(0,340,400,460)
  p.fillStyle='#e9e6e2';p.beginPath();p.ellipse(200,282,232,214,0,0,7);p.fill()
  p.fillStyle='#b5472f';p.beginPath();p.arc(172,136,17,0,7);p.fill()
  text(p,'I',172,137,24,20,white,700);text(p,stop.code.slice(1),224,137,30,70,'#4d4f50',500)
  text(p,stop.name.split('').join('  '),200,228,84,290,'#4a4c4e',700)
  text(p,stop.en,200,358,38,220,'#4a4c4e',500);text(p,readings[stop.name]??'',200,408,28,230,'#4a4c4e',500)
  for(const [other,o,y] of [[next,side,548],[prev,-side,676]] as const){
    if(!other)continue
    text(p,other.name,200+o*18,y,50,170,white);text(p,other.en,200+o*18,y+40,26,150,white,500)
    text(p,readings[other.name]??'',200+o*18,y+66,17,150,white,500)
    arrow(p,200+o*142,y+30,o,66,white)
  }
}

// Commons, 20240907 신분당선 강남역 역명판. Aqua dotted glass occupies
// two of the four wall panels, with a blue enamel strip beneath the glass.
function gangnam(p:Ctx,side:number,prev?:Stop,next?:Stop){
  p.fillStyle='#e5e4e0';p.fillRect(0,0,1500,900)
  p.fillStyle='#878680'
  for(let i=1;i<5;i++)p.fillRect(0,180*i-1,1500,3)
  const g=p.createLinearGradient(0,0,0,900)
  g.addColorStop(0,'#174e73');g.addColorStop(.22,'#3485a6');g.addColorStop(.39,'#b6d1dc')
  g.addColorStop(.57,'#b2d7e1');g.addColorStop(.72,'#47a4c2');g.addColorStop(1,'#197da4')
  p.fillStyle=g;p.fillRect(375,0,750,900)
  p.fillStyle='#d5e4e899';p.beginPath()
  for(let y=24;y<900;y+=28)for(let x=398;x<1120;x+=27){
    const r=2+11*(1-Math.min(1,Math.hypot((x-644)/362,(y-453)/570)))
    p.moveTo(x+r,y);p.arc(x,y,r,0,Math.PI*2)
  }
  p.fill()
  p.fillStyle='#0e3773';p.fillRect(375,343,750,172)
  p.fillStyle='#c42332';p.fillRect(375,515,750,19)
  p.fillStyle='#53646e'
  for(const x of [396,750,1104])for(const y of [21,320,553,877]){
    p.beginPath();p.arc(x,y,5,0,Math.PI*2);p.fill()
  }
  text(p,'D07',590,394,28,53,white,500)
  text(p,'강   남',750,411,69,206,white)
  text(p,'Gangnam',704,467,27,159,white,500)
  for(const [stop,o] of [[prev,-side],[next,side]] as const){
    if(!stop)continue
    const centre=750+o*556,x=centre+(o<0&&stop===next?78:0)
    const c=stop===next?ink:'#666565',yangjae=stop.code==='D08'
    text(p,stop.code,x-125,403,18,42,c,500)
    text(p,stop.name,x-(yangjae?64:42),410,36,109,c)
    if(yangjae)text(p,'(서초구청)',x+26,414,23,105,c)
    text(p,stop.en+(yangjae?' (Seocho-gu Office)':''),x-(yangjae?6:42),446,17,194,c,500)
    text(p,yangjae?'良才 (瑞草區廳)':'新論峴',x-44,471,14,124,c,500)
    if(stop===next)arrow(p,centre+o*132,416,o,47,c)
  }
}

// The 2024-12-30 printed Seoul–Unjeongjungang timetable beside X106.
// This is a dated wall graphic, independent of the running service.
function printedSchedule(p:Ctx){
  const berry='#801344'
  p.fillStyle=white;p.fillRect(1310,40,610,306)
  p.fillStyle=berry;p.fillRect(1310,40,610,70)
  text(p,'GTX A',1371,74,26,98,white,800)
  text(p,'열차운행 시각표',1514,61,21,174,white)
  text(p,'Train Timetable',1514,93,15,168,white,500)
  pill(p,1842,49,51,51,26,white)
  text(p,'서울',1867,69,16,37);text(p,'Seoul',1867,85,10,37)
  text(p,'운정중앙 방면',1388,130,17,121)
  text(p,'To Unjeongjungang',1506,130,12,109,ink,500)
  text(p,'2024.12.30',1843,130,11,77,ink,500)
  for(let j=0;j<2;j++){
    const x=1356+275*j
    p.fillStyle=ink;p.fillRect(x,149,233,1);p.fillRect(x,167,233,1)
    text(p,'시 Hour',x+14,158,9,27);text(p,'분 Minute',x+55,158,9,42)
    for(let i=0;i<10;i++){
      const h=5+j*10+i,y=176+i*15
      const minutes=h===5?[30,45]:h===6?[0,15,25,35,45,55]:h===23?[5,15,25,40,55]:
        h===24?[10,25,38]:[5,15,25,35,45,55]
      text(p,String(h).padStart(2,'0'),x+14,y,11,20)
      minutes.forEach((m,k)=>text(p,String(m).padStart(2,'0'),x+44+k*35,y,11,20))
      p.fillStyle='#b6b5b5';p.fillRect(x,y+7,233,.7)
    }
  }
}

// Commons, 20241230 GTX-A 서울역 역명판. The terminal points to X105 on
// both faces. The timetable stays upright on the right of the assembly.
function seoul(p:Ctx,side:number,prev?:Stop,next?:Stop){
  pill(p,0,26,1310,325,15,'#161719')
  const stop=next??prev
  if(stop){
    const o=next?side:-side,x=662+o*471
    pill(p,x-41,104,82,32,5,white)
    text(p,stop.code,x,121,23,71)
    text(p,stop.name,x,183,55,174,white)
    text(p,stop.en,x,228,21,179,white)
    text(p,readings[stop.name],x,254,17,181,white,500)
    arrow(p,x+o*121,181,o,64,white)
  }
  p.fillStyle=white;p.strokeStyle='#78234a';p.lineWidth=13;p.lineJoin='round'
  const bubble=new Path2D('M388 10H939Q958 10 958 30V456L864 363H388Q368 363 368 343V30Q368 10 388 10Z')
  p.fill(bubble);p.stroke(bubble)
  pill(p,600,57,126,50,9,ink)
  text(p,'X106',663,83,37,104,white)
  text(p,'서울역',663,181,91,281)
  text(p,'Seoul Station',663,252,31,219)
  text(p,'首尔站   ソウル駅',663,294,27,240,ink,500)
  printedSchedule(p)
}

// Commons, 20260707 수인분당선 수원역 역명판 and 20260429 경의중앙선
// 홍대입구역 역명판. The coloured ends are concave at the centre.
function korailCapsule(p:Ctx,side:number,prev?:Stop,next?:Stop,own?:Stop){
  const tone=own?'#31b9ae':'#eaa623'
  for(const [stop,o] of [[prev,-side],[next,side]] as const){
    if(!stop)continue
    p.save();p.translate(768,112);p.scale(o,1);p.fillStyle=tone
    p.fill(new Path2D('M417 -76H690A76 76 0 0 1 690 76H417Q478 0 417 -76Z'));p.restore()
    const x=768+o*581,c=stop===next?ink:own?'#b5d5ce':white
    text(p,stop.code,x-12,71,23,94,c,500,true)
    text(p,stop.name,x-10,112,36,121,c,700,true)
    text(p,stop.en,x-12,151,18,108,c,500,true)
    text(p,readings[stop.name].split(' ')[0],x+75,151,16,52,c,500,true)
  }
  pill(p,335,4,866,216,108,tone);pill(p,358,27,820,170,85,white)
  pill(p,382,47,130,130,65,tone)
  // Two-syllable names are set wide apart.
  const name=own?own.name.length===2?own.name.split('').join('    '):own.name:'수    원'
  text(p,own?.code??'K245',447,115,64,116,white,500,true)
  text(p,name,739,110,102,own?363:274,ink,700,true)
  text(p,own?.en??'Suwon',own?1030:1010,83,42,own?206:157,ink,600,true)
  text(p,own?own.code==='K311'?'孝昌公園':readings[own.name].split(' ')[0]:'水  原',987,143,36,own?146:102,ink,500,true)
}
// Side platforms of the Gyeongui Line below ground, Hyochang Park to Gajwa.
// Commons and field photographs in docs/seoul-station-survey.md.
const gyeongui:Record<string,Pick<Panel,'panels'|'stripe'>>={
  K311:{panels:[1.24,7,0xa3a3a2],stripe:0x8c8c8c},
  K312:{panels:[1.27,7,0xb4b4a6],stripe:0x565a5b},
  K313:{panels:[1,4,0xb3b2ae]},
  K314:{panels:[.73,3,0x494648]},
  K315:{panels:[.66,4,0xc0beb6]}
}

// Earlier SMRT wall strips have a striped wedge above and below the name.
// The 614 wings sweep back on both edges. 618 retains the older typography
// without neighbouring numbers. These stops add a transfer strip.
const wings:Record<string,[string,string,string?]>={
  '523':['#3f398d','#008575'], // Yeongdeungpo-gu Office, 20180915-151228
  '526':['#633a89','#633a89'], // 20250727 5호선 여의도역 역명판
  '540':['#615b94','#169a8b'], // 5호선 역명판 2017.12.22, Wangsimni
  '614':['#c48841','#df925c'], // 20260626 6호선 연신내역 역명판
  '618':['#b06816','#167fbc','数码媒体城'], // Digital Media City, 20191022-092436
  '810':['#c0607a','#c0607a'], // 20240810 암사역 역명판
  '811':['#c0607a','#4a367c']  // 20240810 8호선 천호역 역명판
}
// Lines 7 and 8 keep the same strip along the wall. Every stop listed here
// was checked in a photograph (docs/seoul-elevated-platforms.md). Wings on
// the outer wall of an island platform sweep back on both edges.
type WallWing={hue:string,strip?:string,panels?:Panel['panels'],old?:boolean,swept?:boolean}
// Stops without panels keep the shared tile pattern. 709 stands in the open and draws its own strip on the tiled bay.
export const jangamStrip=0x4f7a35
const slab=(shade:number):WallWing['panels']=>[1.2,4,shade]
const wallWings:Record<string,WallWing>={}
const olive='#606d3d',late='#69763f',rose='#c0607a'
for(const code of [716,717,718,719,724,725,726,730,733,734,736,737,738,739,741,743,745,747,749])
  wallWings[code]={hue:olive,old:true}
for(const code of [720,721,722,723,727,731,735])wallWings[code]={hue:late}
wallWings[732]={hue:late,panels:[.6,3,0xe6e6e2]}
wallWings[740]={hue:olive,panels:slab(0xe4e2dd),old:true}
wallWings[744]={hue:'#567537',strip:'#2f9e74',panels:slab(0xe5c9bb),old:true}
wallWings[709]={hue:'#4f7a35',old:true,swept:true}
wallWings[748]={hue:late,old:true,swept:true}
for(const [code,shade] of [[712,0x67a84c],[713,0x6fa3a8],[714,0xcfc5c1],[715,0xcfc9c9],[729,0xcac7c2],[742,0xa3c2a6],[750,0xc6c5c2]])
  wallWings[code]={hue:olive,panels:slab(shade),old:true,swept:true}
// Transfer line colour above the green strip.
for(const [code,strip] of [[717,'#d98a4a'],[725,'#8f78b4'],[727,'#3aa277'],[734,'#e6814c'],[736,'#6fb9d8']] as const)wallWings[code].strip=strip
for(const code of [812,813,816,818,819,823,824,825,826,827])wallWings[code]={hue:rose}
wallWings[814]={hue:rose,strip:'#3aa277',panels:slab(0xe2e0da)}
wallWings[815]={hue:rose,panels:slab(0xe0ddd6)}
wallWings[817]={hue:rose,panels:slab(0xb9b2a8)}
// Every stop opened with the second phase carries the same sign. Boards on
// tiled side walls end square. The tunnel wall opposite an island and the
// Eungam loop have wings swept back on both edges. Photographs are listed
// in docs/seoul-underground-platforms.md.
const wingTone:Record<string,string>={K5:'#4e4585',K6:'#b06f2c',K7:'#5d6c36',K8:'#b85a74'}
// Strip of the crossing line above the plain strip, on tiled walls. Tones
// are estimates from the sign photographs in docs/seoul-platform-form.md.
const transferStrips:Record<string,string>={
  '518':'#16835a','525':'#1c4fa3','547':'#cf6f7d','612':'#df7a3a','622':'#3f9e5f',
  '626':'#6b48b8','633':'#e08a58','634':'#4a3f86','644':'#17429c','645':'#4c6b43'
}
// Second names in brackets after the name, each read from a photograph
// listed in docs/seoul-platform-form.md.
const secondNames:Record<string,string>={
  '716':'서울과학기술대','720':'한국열린사이버대','721':'서일대입구','738':'살피재','744':'구로구청',
  '813':'평화의문','814':'송파구청','815':'한솔병원','823':'성남법원·검찰청','824':'신구대학교'
}
// Walls of Lines 5 to 8 carry the strip above eye level: its middle is about
// 1.9 m over the floor when read against tile courses, benches and wall feet.
const highStrip=.46
const loopWings=['611','613','614','615','618']
function wing(route:string,st:Platform):Panel{
  const {stop}=st,tone=wingTone[route.slice(0,2)]
  const wall=wallWings[stop.code]
  const [line,strip,cn]=wall?[wall.hue,wall.strip??wall.hue]:wings[stop.code]??[tone,transferStrips[stop.code]??tone]
  const old=wall?!!wall.old:stop.code==='614'||stop.code==='618'
  const swept=wall?!!wall.swept:wings[stop.code]?stop.code==='614':st.layout==='island'||loopWings.includes(stop.code)
  // Extend the enamel strip to the adjoining wall. The vertical centre
  // of the printed strip is 39 px above the plaque's mounting centre.
  const up=/^K[5-8]/.test(route)?highStrip:0
  const bands:Panel['bands']=[[2.60+up,.338,parseInt(line.slice(1),16)]]
  if(stop.code==='618')bands.push([2.878+up,.102,0x167fbc],[2.81+up,.033,0x064dca])
  else if(strip!==line)bands.push([2.86+up,.138,parseInt(strip.slice(1),16)])
  // Joints of square and upright tiles are already in the wall finish.
  const panels:Panel['panels']=wall?wall.panels&&wall.panels[1]>4?undefined:wall.panels:!wings[stop.code]||/^(523|540|810)$/.test(stop.code)?undefined:
    stop.code==='526'?[.55,6,0xe4dfd8]:[.69,5,0xe6e5df]
  return {at:2.49+up,width:4.32,height:2.07,px:1536,py:736,bands,panels,enamel:true,paint(p,side,prev,next){
    if(strip!==line){
      p.fillStyle=strip;p.fillRect(0,212,1536,49)
      if(stop.code==='618'){p.fillStyle='#064dca';p.fillRect(0,242,1536,12)}
    }
    // Transfer guide on the trailing side: printed on the green strip at
    // Jamsil (7524), on a separate orange plate at Garak Market (5505).
    if(wall&&(stop.code==='814'||stop.code==='817')){
      const x=768-side*(stop.code==='817'?485:560),orange=stop.code==='817'
      if(orange){p.fillStyle='#e07a34';p.fillRect(x-270,196,540,66)}
      p.save();p.translate(x+side*(orange?232:165),orange?229:237);p.scale(side,1)
      p.strokeStyle=white;p.lineWidth=7;p.beginPath();p.moveTo(-20,0);p.lineTo(16,0);p.moveTo(1,-15);p.lineTo(17,0);p.lineTo(1,15);p.stroke();p.restore()
      text(p,orange?'3호선 갈아타는 곳':'2호선 갈아타는 곳',x,orange?229:237,orange?44:34,orange?380:270,white)
    }
    p.save();p.translate(768,329);p.scale(-side,1)
    const top=swept?'M-184 -65L70 -326H486L232 -65Z':'M-184 -65L42 -326H200V-65Z'
    const bottom=swept?'M-184 65L130 405H543L232 65Z':'M-184 65L88 405H200V65Z'
    const blades=new Path2D(top+' '+bottom)
    p.fillStyle=line;p.fill(blades);p.clip(blades)
    p.fillStyle='#f2f2eb'
    for(let i=0;i<8;i++){
      p.fillRect(-200,-325+i*20,768,15-i*1.9)
      p.fillRect(-200,388-i*20,768,15-i*1.9)
    }
    p.restore()
    p.fillStyle=line;p.fillRect(0,269,1536,120)
    pill(p,710,146,116,116,58,white)
    text(p,stop.code,768,206,53,107,line)
    const cheonho=stop.code==='811'
    const second=wall&&secondNames[stop.code]
    if(second){
      // Both parts keep clear of the arrows, 250 px to either side.
      const size=old?86:75,first=stop.name.length*size*.88,rest=(second.length+.5)*38,fit=Math.min(1,450/(first+rest+10))
      const at=769-(first+rest+10)*fit/2
      text(p,stop.name,at+first*fit/2,329,size*Math.max(fit,.8),first*fit,white)
      text(p,'('+second+')',at+(first+10+rest/2)*fit,336,42*Math.max(fit,.8),rest*fit,white)
    }else text(p,stop.name,cheonho?682:769,329,old?86:75,cheonho?172:456,white)
    if(cheonho)text(p,'(풍납토성)',886,340,44,191,white)
    const cx=768-side*48
    text(p,stop.en+(cheonho?' (Pungnaptoseong)':''),cx,437,44,286,white,500)
    text(p,cn?cn+'  '+readings[stop.name]:readings[stop.name],cx-side*19,496,29,238,white,500)
    for(const [near,o] of [[prev,-side],[next,side]] as const){
      if(!near)continue
      const x=768+o*516,c=near===next?white:'#e3ddea'
      if(!old){
        pill(p,x-129,293,72,72,36,c)
        text(p,near.code,x-93,329,31,62,line)
      }
      const mid=x+(old?0:39)
      text(p,near.name,mid,302,39,176,c)
      text(p,near.en,mid,340,22,182,c,500)
      text(p,readings[near.name]??'',mid,369,17,181,c,500)
    }
    if(next){
      arrow(p,768+side*(old?691:284),329,side,old?107:67,white)
      if(old){
        p.save();p.translate(768+side*268,329);p.scale(side,1)
        p.fillStyle=white;p.fill(new Path2D('M-19 -22L22 0L-19 22Z'));p.restore()
      }
    }
    if(stop.code==='526'){
      const to=next?.code==='527'?side:-side,x=768+to*507
      p.fillStyle=white;p.fillRect(x-250,394,500,102)
      arrow(p,x+to*207,445,to,58,ink)
      p.fillStyle='#a58d5e';p.fillRect(x-129,394,245,102)
      pill(p,x-122,409,71,71,36,white);text(p,'9',x-87,447,48,50,ink)
      text(p,'개화',x+30,410,22,143,white)
      text(p,'Gaehwa',x+30,431,13,145,white)
      text(p,'중앙보훈병원',x+30,456,23,143,white)
      text(p,'VHS Medical Center',x+30,481,13,145,white)
      text(p,'갈아타는 곳',x-to*190,429,25,112)
      text(p,'Transfer',x-to*190,463,20,108)
    }
  }}
}

// Boards of the later extensions fill one 1.2 × 0.6 m wall panel. A white
// face in a frame of the line colour carries the route diagram, with the
// next stop under the arrow. Photographs are listed in
// docs/seoul-elevated-platforms.md.
function routeBoard(stop:Stop,hue:string,edge:number,width=1.2,height=.6):Panel{
  // Taller boards at two stops space the same rows out and print larger.
  const py=Math.round(960*height/width),k=py/480,z=Math.min(1.25,k)
  return {width,height,px:960,py,edge,paint(p,side,prev,next){
    const {name}=stop,size=(name.length>5?68:86)*z,line=289*k
    // The only board at Sinnae points back to Bonghwasan.
    const head=stop.code==='648'&&!next?-side:side
    p.fillStyle=hue;p.fillRect(0,0,960,py)
    p.fillStyle=white;p.fillRect(24,24,912,py-48)
    const wide=Math.min(560,name.length*size*1.02),x=480+52*z,r=48*z,left=x-wide/2-26*z-2*r
    pill(p,left,103*k-r,2*r,2*r,r,hue);text(p,stop.code,left+r,105*k,39*z,80*z,white)
    text(p,name,x,103*k,size,560)
    text(p,stop.en,480,173*k,40*z,640);text(p,readings[name]??'',480,225*k,31*z,700,ink,500)
    p.strokeStyle='#59555c';p.lineWidth=7;p.setLineDash([7,6]);p.beginPath()
    p.moveTo(68,line);p.lineTo(893,line);p.stroke();p.setLineDash([])
    pill(p,452,line-28,56,56,28,'#59555c');pill(p,459,line-21,42,42,21,white)
    arrow(p,480+head*381,line,head,76,'#59555c')
    for(const [near,o] of [[prev,-side],[next,side]] as const){
      const u=480+o*225
      pill(p,u-16,line-16,32,32,16,'#59555c')
      if(!near)continue
      const c=near===next||head!==side?ink:'#8a878c'
      text(p,near.name,u,348*k,42*z,320,c);text(p,near.en,u,389*k,24*z,320,c,500)
      text(p,readings[near.name]??'',u,422*k,20*z,320,c,500)
    }
  }}
}
// Lit lime boards of the 2012 extension, and the unlit one at Gulpocheon.
function limeBoard(stop:Stop,lit:boolean):Panel{
  return {width:1.2,height:.6,px:960,py:480,edge:lit?0x2b2b26:0x8a8d88,paint(p,side,prev,next){
    p.fillStyle=lit?'#83b63c':'#6a8a2c';p.fillRect(0,0,960,480)
    if(lit){
      const g=p.createLinearGradient(0,0,0,480)
      g.addColorStop(0,'#83b03a');g.addColorStop(.5,'#abd65c');g.addColorStop(1,'#7eac36');p.fillStyle=g;p.fillRect(0,0,960,480)
    }
    const wide=Math.min(470,stop.name.length*98)
    text(p,stop.name,480,142,94,470,white,700);text(p,stop.code,480+wide/2+42,96,32,64,white)
    text(p,stop.en,480,216,38,470,white);text(p,readings[stop.name]??'',480,260,30,470,white,500)
    p.fillStyle='#f2d53a';p.save();p.translate(480+side*(wide/2+(side>0?100:52)),142);p.scale(side,1)
    p.fill(new Path2D('M-14 -18L16 0L-14 18Z'));p.restore()
    for(const [near,o] of [[prev,-side],[next,side]] as const){
      if(!near)continue
      const c=near===next?white:'#c9dba6',u=480+o*290
      text(p,near.name,u,344,56,320,c);text(p,near.en,u,392,29,320,c,500)
      text(p,readings[near.name]??'',u,428,24,320,c,500)
    }
  }}
}

// Lit boards of the Gimpo Goldline, 2019 to 2026: a dotted line with a ring
// for this station and an arrow towards the next one.
function goldline(stop:Stop):Panel{
  const tone='#a98a2c'
  return {width:1.34,height:.66,px:960,py:472,edge:0x8a7134,paint(p,side,prev,next){
    p.fillStyle='#eef2f6';p.fillRect(0,0,960,472)
    const wide=stop.name.length>3
    pill(p,(wide?300:368)-44,56,88,88,44,tone)
    text(p,stop.code,wide?300:368,101,30,72,white)
    text(p,stop.name.length===2?stop.name.split('').join('  '):stop.name,wide?510:510,100,82,340)
    text(p,stop.en,480,176,38,460,ink,500);text(p,readings[stop.name]??'',480,220,30,460,ink,500)
    p.strokeStyle='#6d747c';p.lineWidth=5;p.setLineDash([5,7]);p.beginPath()
    p.moveTo(prev||side<0&&next?96:480,284);p.lineTo(next&&side>0||prev&&side<0?864:480,284)
    if(prev&&next){p.moveTo(96,284);p.lineTo(864,284)}
    p.stroke();p.setLineDash([])
    p.fillStyle='#eef2f6';p.beginPath();p.arc(480,284,17,0,Math.PI*2);p.fill()
    p.lineWidth=7;p.stroke()
    for(const [station,o] of [[prev,-side],[next,side]] as const){
      if(!station)continue
      const x=480+o*245,c=station===next?ink:'#969ba0'
      p.fillStyle='#6d747c';p.beginPath();p.arc(x,284,9,0,Math.PI*2);p.fill()
      text(p,station.name.length===2?station.name.split('').join('  '):station.name,x,346,46,300,c)
      text(p,station.en,x,389,22,300,c,500);text(p,readings[station.name]??'',x,419,19,300,c,500)
      if(station===next)arrow(p,480+o*388,284,o,58,'#6d747c')
    }
  }}
}

// 20260829 인천국제공항철도 홍대입구역 역명판. Keep the pictogram
// above the type and destination pair below the fine white rule.
function airportHongik(p:Ctx,side:number,_prev?:Stop,next?:Stop){
  p.fillStyle='#505b5f';p.fillRect(0,0,672,896)
  airportMark(p,336,198,114)
  text(p,'홍대입구',336,418,84,402,white)
  text(p,'Hongik Univ.',336,502,44,362,white,500)
  text(p,'弘大入口',336,558,31,315,white,500)
  p.fillStyle=white;p.fillRect(64,627,544,4)
  const stops=next?.code==='A02'?
    [['공덕','Gongdeok','孔德'],['서울역','Seoul Station','ソウル駅  首尔站']]:
    [['디지털미디어시티','Digital Media City','数码媒体城'],['김포공항',"Gimpo Int'l Airport",'金浦空港']]
  for(const [i,[ko,en,sub]] of stops.entries()){
    const x=336-side*93,y=708+i*91
    text(p,ko,x-98,y,43,168,white)
    text(p,en,x+105,y-13,23,191,white,500)
    text(p,sub,x+105,y+16,19,187,white,500)
  }
  arrow(p,336+side*211,753,side,124,white)
}

// The same slate plate at Seoul, Gongdeok, Digital Media City and, twice as
// wide as high, Magongnaru. The list gives the next stop and a hub beyond.
function airportSlate(line:Line,stop:Stop,wide=false):Panel['paint']{
  return (p,side,_prev,next)=>{
    p.fillStyle='#505b5f';p.fillRect(0,0,wide?1024:672,wide?512:896)
    const x=wide?300:336,y=wide?110:198,r=wide?74:114
    airportMark(p,x,y,r)
    text(p,stop.name,x,wide?262:418,wide?82:84,wide?440:520,white)
    text(p,stop.en,x,wide?342:502,wide?42:44,wide?440:520,white,500)
    text(p,readings[stop.name]??'',x,wide?400:558,31,wide?440:520,white,500)
    p.fillStyle=white
    if(wide)p.fillRect(552,60,4,392)
    else p.fillRect(64,627,544,4)
    if(!next)return
    const at=line.stops.findIndex(s=>s.code===stop.code),step=Math.sign(line.stops.findIndex(s=>s.code===next.code)-at)
    const hub=line.stops.find((s,i)=>(i-at)*step>1&&['A01','A03','A05','A10'].includes(s.code)&&
      !line.stops.some((q,j)=>(j-at)*step>1&&(i-j)*step>0&&['A01','A03','A05','A10'].includes(q.code)))
    const cx=wide?790:336-side*93
    for(const [i,s] of [next,...(hub?[hub]:[])].entries()){
      const h=wide?120+i*100:708+i*91
      text(p,s.name,cx-98,h,43,168,white)
      text(p,s.en,cx+105,h-13,23,191,white,500)
      text(p,readings[s.name]??'',cx+105,h+16,19,187,white,500)
    }
    if(wide)arrow(p,790,390,side,130,white)
    else arrow(p,336+side*211,753,side,124,white)
  }
}
// Cargo Terminal: a pale stadium in a navy frame, set in the fluted band.
function cargoTerminal(stop:Stop):Panel['paint']{
  return p=>{
    p.clearRect(0,0,1536,296)
    pill(p,0,0,1536,296,148,'#1f3f74');pill(p,20,20,1496,256,128,'#eceae4')
    text(p,stop.name,520,152,120,660,'#1c3f78')
    text(p,stop.en,1130,112,54,500,'#1c3f78',500)
    text(p,readings[stop.name]??'',1130,192,44,460,'#1c3f78',500)
  }
}

// Line 2, Commons: Wangsimni (20180916-080526), Jamsil
// (20180914-141438), Yeoksam (20250705). The first two are short
// plaques. Yeoksam has the adjoining stations in the continuous band.
function greenPlaque(stop:Stop):Panel{
  const yeoksam=stop.code==='221',wangsimni=stop.code==='208'
  const tone='#126a3b',w=yeoksam?2048:1024
  const ko=yeoksam?'(센터필드)':wangsimni?'(성동구청)':'(송파구청)'
  const en=yeoksam?'(Centerfield)':wangsimni?'(Seongdong-gu Office)':'(Songpa-gu Office)'
  return {width:yeoksam?4.16:2.76,height:yeoksam?.52:.69,px:w,py:256,
    bands:stop.code==='216'?[]:[[2.49,yeoksam?.18:.22,0x126a3b]],enamel:true,
    paint(p,side,prev,next){
      if(yeoksam){
        p.fillStyle=tone;p.fillRect(0,84,w,88)
        for(const [station,o] of [[prev,-side],[next,side]] as const){
          if(!station)continue
          const x=1024+o*791
          pill(p,x-160,100,56,56,28,white)
          text(p,station.code,x-132,128,26,48,tone)
          text(p,station.name,x-34,128,45,113,white)
          text(p,station.en,x+97,111,26,123,white)
          text(p,readings[station.name],x+97,147,18,126,white)
        }
        if(next)arrow(p,1024+side*567,128,side,51,white)
      }
      p.save();p.translate((w-1024)/2,0)
      pill(p,0,0,1024,256,128,tone)
      pill(p,23,22,978,212,106,'#efefef')
      pill(p,54,60,136,136,68,'#087639')
      text(p,stop.code,122,128,62,117,white)
      text(p,wangsimni?stop.name:stop.name.split('').join('  '),452,85,89,272)
      text(p,ko,742,99,48,252)
      text(p,stop.en,452,152,37,253)
      text(p,en,751,154,29,268)
      text(p,readings[stop.name],451,204,32,273,ink,500)
      p.restore()
    }}
}

// Commons, Siheung_City_Hall_Stn._board. One lobe on each side of the white
// capsule; the stop behind the train is dimmed and only the next has an arrow.
const seohaeCapsule=(stop:Stop)=>(p:Ctx,side:number,prev?:Stop,next?:Stop)=>{
  const green='#5fb336'
  pill(p,8,42,1744,180,90,green)
  for(const [other,o] of [[prev,-side],[next,side]] as const){
    if(!other)continue
    const x=880+o*640,ahead=other===next,c=ahead?white:'#3d7a2a'
    p.fillStyle=ahead?white:'#6f7a72';p.beginPath();p.arc(x-104,104,27,0,7);p.fill()
    text(p,other.code,x-104,105,22,46,ahead?ink:green,600)
    text(p,other.name,x+(other.name.length>3?18:6),102,46,176,c)
    text(p,other.en,x+8,146,25,196,c,500)
    text(p,readings[other.name]??'',x+8,180,20,196,c,500)
    if(ahead){
      p.save();p.translate(880+o*800,132);p.scale(o,1);p.strokeStyle=white;p.lineWidth=9
      p.beginPath();p.moveTo(-34,0);p.lineTo(24,0);p.moveTo(-4,-27);p.lineTo(24,0);p.lineTo(-4,27);p.stroke();p.restore()
    }
  }
  pill(p,372,2,1016,260,130,green);pill(p,398,28,964,208,104,white)
  p.fillStyle=green;p.beginPath();p.arc(508,132,72,0,7);p.fill()
  text(p,stop.code,508,133,60,122,white,500)
  const long=stop.name.length>4
  text(p,stop.name,long?800:760,long?132:132,102,long?400:330)
  text(p,stop.en,1165,104,46,310,ink,500)
  text(p,readings[stop.name]??'',1165,160,34,310,ink,500)
}

// 7호선 도봉산역 역명판, Commons and two visits in 2026. A green house
// outline over the window sill. Only the neighbour ahead is printed.
function dobongsan(p:Ctx,side:number,prev?:Stop,next?:Stop){
  p.fillStyle='#4a632c'
  p.fill(new Path2D('M480 6L948 398V792H12V398Z'))
  pill(p,408,64,144,144,72,'#e9ebe2');text(p,'710',480,140,72,122,'#4a632c')
  text(p,'도봉산',480,300,142,470,white)
  p.fillStyle='#e9ebe2';p.fillRect(12,398,936,10);p.fillRect(12,592,936,10)
  text(p,'Dobongsan',480,456,74,420,white,500)
  text(p,readings['도봉산'],480,540,46,420,white,500)
  const stop=next??prev,o=next?side:-side
  if(!stop)return
  arrow(p,480+o*175,700,o,118,white)
  text(p,stop.name,480-o*70,672,76,250,white)
  text(p,stop.en,480-o*70,744,36,240,white,500)
}

// 203 을지로3가, 217 잠실새내 and 220 선릉 hang plain green frames on the panel walls, the
// last one upright. No strip runs behind them. The Sillim Line prints the
// same layout in navy straight on a wall panel, without a frame.
function lineBoard(stop:Stop,tall=false,sillim=false):Panel{
  const w=tall?736:1024,h=tall?1008:592
  return {width:w/768,height:h/768,px:w,py:h,edge:sillim?0xd4d5d3:0x2c7a34,
    paint(p,side,prev,next){
      const {name,en,code}=stop,c=w/2,tone=sillim?'#1f3c83':'#3a8f35'
      p.fillStyle=sillim?'#e9e9e6':'#f0f1f1';p.fillRect(0,0,w,h)
      if(!sillim){p.strokeStyle=tone;p.lineWidth=34;p.strokeRect(17,17,w-34,h-34)}
      const round=tall?[c,190,76]:[262,140,56]
      pill(p,round[0]-round[2],round[1]-round[2],round[2]*2,round[2]*2,round[2],tone)
      text(p,code,round[0],round[1]+3,round[2]*.95,round[2]*1.6,white)
      const x=tall?c:612
      text(p,name,x,tall?355:142,tall?150:120,tall?w-120:560)
      text(p,en,tall?c:612,tall?478:232,tall?62:48,w-160)
      text(p,readings[name]??'',tall?c:612,tall?552:288,tall?42:34,w-160,ink,500)
      const y=tall?700:400,reach=tall?200:270
      p.strokeStyle='#9da0a2';p.lineWidth=5;p.beginPath();p.moveTo(c-reach-60,y);p.lineTo(c+reach+60,y);p.stroke()
      arrow(p,c+side*(reach+70),y,side,44,'#6b6e70')
      pill(p,c-19,y-19,38,38,19,'#9da0a2');pill(p,c-12,y-12,24,24,12,white)
      for(const [station,o] of [[prev,-side],[next,side]] as const){
        if(!station)continue
        const at=c+o*reach,shade=o===side?ink:'#8b8d90'
        pill(p,at-15,y-15,30,30,15,shade)
        text(p,station.name,at,y+68,tall?58:48,tall?260:330,shade)
        text(p,station.en,at,y+(tall?126:116),tall?30:25,tall?250:320,shade,500)
      }
    }}
}

// Flat pill boards with the name on the line colour and white ends.
// Gasan Digital Complex and Sanseong, linked in
// docs/seoul-elevated-platforms.md. Sizes are read against the wall tiles.
function pillBoard(stop:Stop,width:number,px:number,hue:string,from:number,to:number,central:boolean):Panel{
  return {width,height:width*192/px,px,py:192,paint(p,side,prev,next){
    pill(p,0,0,px,192,96,'#8f979b');pill(p,7,7,px-14,178,89,white)
    // The arrow end is the wider one, on whichever side the train heads.
    const l=side<0?from:px-to,r=side<0?to:px-from,w=r-l,cn=readings[stop.name]??''
    p.fillStyle=hue;p.fillRect(l,7,w,178)
    const disc=central?l+w*.48:l+94
    pill(p,disc-62,34,124,124,62,white);text(p,stop.code,disc,97,58,104,hue)
    if(central){
      text(p,stop.name,(l+disc-62)/2,97,76,disc-l-92,white)
      const x=(disc+62+r)/2,room=r-disc-92
      text(p,stop.en,x,74,56,room,white);text(p,cn,x,137,36,room,white,500)
    }else{
      text(p,stop.name.split('').join('  '),l+w*.45,97,92,w*.34,white)
      const x=l+w*.81
      text(p,stop.en,x,75,48,w*.31,white,500);text(p,cn,x,130,34,w*.31,white,500)
    }
    for(const [near,o] of [[prev,-side],[next,side]] as const){
      if(!near)continue
      const lead=near===next,x=o<0?(l+(lead?170:40))/2:(px+r-(lead?170:40))/2,c=lead?ink:hue
      text(p,near.name,x,66,58,220,c);text(p,near.en,x,115,32,220,c,500)
      text(p,readings[near.name]??'',x,149,24,200,c,500)
    }
    if(next)arrow(p,side<0?84:px-84,96,side,100,ink)
  }}
}

// First-phase stations of Lines 1 and 2 share a round-ended plaque on a band
// in the line colour. Photographs are linked in
// docs/seoul-underground-platforms.md. Lines 3 and 4 use line-plaques.ts.
const metroTone:Record<string,string>={K1:'#2b4a8f',K2:'#12763f'}
// Dongmyo adds the orange of Line 6 above the navy band (#3510, #25765).
// Jongno 3-ga has orange over purple between its boards and navy only beside
// the name (#271 of July 2024, #41364).
const crossing:Record<string,[height:number,width:number,color:number][]>={
  '127':[[2.655,.15,0xcf8257],[2.49,.18,0x2b4a8f]],
  '130':[[2.575,.17,0xe88a2c],[2.405,.17,0x5f3f86]]}
// Square boards at Sinseol-dong (#1297, #34006), Dongdaemun (#1299, #34013)
// and Jongno 5-ga (#52, #2243).
function framed(stop:Stop):Panel{
  const navy='#25408f',grey='#55585c'
  return {width:1.36,height:1.1,px:680,py:550,edge:0x27418c,bands:[[2.98,.3,0x8f9395]],
    paint(p,side,prev,next){
      p.fillStyle=navy;p.fillRect(0,0,680,550)
      p.fillStyle='#f3f4f5';p.fillRect(13,13,654,524)
      const long=stop.name.length>3
      pill(p,long?144:158,72,92,92,46,navy)
      text(p,stop.code,long?190:204,119,41,82,white)
      text(p,stop.name,long?384:390,118,86,long?290:270)
      text(p,stop.en,340,200,37,420,ink,500)
      text(p,readings[stop.name]??'',340,248,29,440,ink,500)
      p.strokeStyle=grey;p.lineWidth=4;p.setLineDash([5,5]);p.beginPath()
      p.moveTo(65,334);p.lineTo(615,334);p.stroke();p.setLineDash([])
      pill(p,322,316,36,36,18,grey);pill(p,328,322,24,24,12,white)
      for(const [near,o] of [[prev,-side],[next,side]] as const){
        if(!near)continue
        const x=340+o*156,c=near===next?ink:'#7b7e82'
        pill(p,x-11,323,22,22,11,grey)
        text(p,near.name,x,407,42,210,c)
        text(p,near.en,x,449,21,200,c,500)
        text(p,readings[near.name]??'',x,481,18,200,c,500)
      }
      if(next)arrow(p,340+side*276,334,side,64,grey)
    }}
}
function metroCapsule(route:string,stop:Stop,dir=1):Panel|undefined{
  const n=Number(stop.code.split('-')[0]),tone=metroTone[route.slice(0,2)]
  if(!tone||route.startsWith('K1')&&!(n>124&&n<132))return
  const metro1=route.startsWith('K1')
  if(metro1&&(renewed.has(stop.code)||refaced(route,stop.code,dir)))return framed(stop)
  const w=2048,bands:Panel['bands']=metro1&&crossing[stop.code]||[[2.49,.18,parseInt(tone.slice(1),16)]]
  return {width:4.16,height:.52,px:w,py:256,
    bands,enamel:true,
    paint(p,side,prev,next){
      p.fillStyle=tone;p.fillRect(0,84,w,88)
      for(const [station,o] of [[prev,-side],[next,side]] as const){
        if(!station)continue
        const x=1024+o*791
        pill(p,x-160,100,56,56,28,white)
        text(p,station.code,x-132,128,26,48,tone)
        text(p,station.name,x-34,128,45,113,white)
        text(p,station.en,x+97,111,26,123,white)
        text(p,readings[station.name]??'',x+97,147,18,126,white)
      }
      if(next)arrow(p,1024+side*567,128,side,51,white)
      p.save();p.translate((w-1024)/2,0)
      pill(p,0,0,1024,256,128,tone)
      pill(p,23,22,978,212,106,'#efefef')
      pill(p,54,60,136,136,68,tone)
      text(p,stop.code,122,128,62,117,white)
      const {name}=stop
      text(p,name.length<4?name.split('').join('  '):name,580,92,96,600)
      text(p,stop.en,580,164,42,600)
      text(p,readings[name]??'',580,207,29,560,ink,500)
      p.restore()
    }}
}

// Ui-Sinseol Line: a backlit black board set flush into the white wall
// panels, 2.4 m wide beside 1.2 m panels. Hwagye and Samyang Sageori
// photographs are linked in docs/seoul-station-survey.md. The lime disc
// carries the station number instead of the operator's mark.
const uiSub:Record<string,[string,string]>={
  S110:['도선사입구','Doseonsa'],S112:['덕성여대',"Duksung Women's University"],S118:['서경대','Seokyeong University'],
  S119:['국민대입구','Kookmin University'],S120:['돈암','Donam']
}
const uiBoard=(stop:Stop):Panel=>({width:2.44,height:1.3,px:1200,py:640,edge:0x55595c,bands:[],panels:[.9,3,0xe9e9e7],
  paint(p,side,prev,next){
    const lime='#9bc92e',dim='#8d9089',sub=uiSub[stop.code],up=sub?24:0
    p.fillStyle='#17181a';p.fillRect(0,0,1200,640)
    const size=stop.name.length>5?86:104
    p.font='700 '+size+'px '+stationFont(false,stop.name)
    const w=Math.min(700,p.measureText(stop.name).width||400),x=600+66
    pill(p,x-w/2-136,58-up,104,104,52,lime)
    text(p,stop.code,x-w/2-84,113-up,40,88,'#17181a',700)
    text(p,stop.name,x,112-up,size,w,white,700)
    if(sub)text(p,'('+sub[0]+')',600,172,42,600,white)
    text(p,stop.en+(sub?' ('+sub[1]+')':''),600,sub?226:210,sub?40:48,1040,white)
    text(p,readings[stop.name]??'',600,sub?276:268,sub?34:38,900,white,500)
    // A dotted line with this station ringed at the centre.
    p.fillStyle=white
    for(let u=170;u<1030;u+=9)p.fillRect(u,349,5,14)
    if(next){
      p.save();p.translate(600+side*452,356);p.scale(side,1)
      p.fill(new Path2D('M42 0L-4 -40L-22 -40L8 -8H-60V8H8L-22 40H-4Z'));p.restore()
    }
    pill(p,574,330,52,52,26,white);pill(p,585,341,30,30,15,'#17181a')
    for(const [near,o] of [[prev,-side],[next,side]] as const){
      if(!near)continue
      const u=600+o*272,c=near===next?white:dim
      pill(p,u-15,341,30,30,15,c)
      text(p,near.name,u,440,56,330,c,700)
      text(p,near.en,u,498,34,330,c)
      text(p,readings[near.name]??'',u,542,26,330,c,500)
    }
  }})

// Physical dimensions are estimated from wall tiles and neighbouring
// fittings. Panels without a steel edge use the canvas silhouette.
export function stationPlaque(line:Line,st:Platform,dir=1):Panel|undefined{
  if(st.outside&&/^K[4cf]$/.test(line.code)&&st.stop.code!=='K114')return linePlaque(line,st)
  if(line.code==='Km')return goldline(st.stop)
  if(line.code==='K7'&&st.stop.code==='710')return {width:1.34,height:1.12,px:960,py:800,paint:dobongsan}
  if(line.code==='K7'&&st.stop.code==='709')return wing(line.code,st)
  if(line.code==='K6'&&st.stop.code==='648')return routeBoard(st.stop,'#a8522b',0xa8522b,1.5,1.05)
  if(st.outside&&line.code==='Ka')return {width:1.02,height:.75,px:816,py:600,edge:0x34363a,paint:incheonBlue(st.stop)}
  if(line.code==='Ka'){
    const n=Number(st.stop.code.slice(1))
    return n>=112&&n<=132?{width:1.09,height:2.18,px:512,py:1024,edge:0xaeb2b7,paint:incheonPanel(st.stop)}:
      {width:1.36,height:1,px:816,py:600,edge:0x34363a,paint:incheonBlue(st.stop)}
  }
  if(line.code==='Ki'&&!st.outside&&st.layout==='side')return {width:4.4,height:.66,px:1760,py:264,paint:seohaeCapsule(st.stop)}
  if(line.code==='Kb')return {width:1.74,height:.98,px:1044,py:588,edge:0x34363a,paint:incheonOrange(st.stop)}
  if(st.outside)return /^K2S?$/.test(line.code)?elevatedPlaque(st.stop):undefined
  if(line.code==='K7'&&!st.outside){
    const n=+st.stop.code
    if(n>750&&n<757||n===758)return limeBoard(st.stop,n!==758)
    if(n>756)return routeBoard(st.stop,'#67702c',n<760?0x67702c:0x24241f)
  }
  if(line.code==='K8'&&+st.stop.code<810)return st.stop.code==='809'?routeBoard(st.stop,'#ad1858',0x454b4b,1.2,.98):routeBoard(st.stop,'#ad1858',0x27252c)
  // The Hanam extension has bare panel walls with framed boards.
  if(line.code==='K5'&&/^55[4-8]$/.test(st.stop.code))return routeBoard(st.stop,'#5b3f96',0x5b3f96)
  if(line.code==='K8'&&st.stop.code==='820')return routeBoard(st.stop,'#cf4356',0xcf4356,1.1,.68)
  if(line.code==='K7'&&st.stop.code==='746')return pillBoard(st.stop,3.6,1880,'#7b8420',480,1392,true)
  if(line.code==='K8'&&st.stop.code==='822')return pillBoard(st.stop,2.3,1472,'#bf3d78',462,1108,false)
  // Gasan and Sanseong carry pill boards, Bokjeong hangs its name on the columns.
  if(/^K[5-8]/.test(line.code)&&!/^(746|820|822)$/.test(st.stop.code)&&(wings[st.stop.code]||secondPhase(line.code,st.stop.code)))return wing(line.code,st)
  if(line.code==='K2'&&['208','216','221'].includes(st.stop.code))return greenPlaque(st.stop)
  if(line.code==='K2'&&['203','217','220'].includes(st.stop.code))return lineBoard(st.stop,st.stop.code==='220')
  if(line.code==='Kn')return lineBoard(st.stop,false,true)
  if(line.code==='K3'||line.code==='K4')return linePlaque(line,st)
  if(line.code==='Ke'){
    const code=st.stop.code
    if(['A01','A02','A04'].includes(code))return {width:1.5,height:2,px:672,py:896,edge:0x565656,paint:airportSlate(line,st.stop)}
    if(code==='A042')return {width:2.4,height:1.2,px:1024,py:512,edge:0x565656,paint:airportSlate(line,st.stop,true)}
    if(code==='A09')return {width:2.6,height:.5,px:1536,py:296,paint:cargoTerminal(st.stop)}
  }
  switch(line.code+'-'+st.stop.code){
    case 'Ke-A03':return {width:1.5,height:2,px:672,py:896,edge:0x565656,paint:airportHongik,
      panels:[.94,4,0x858181]}
    case 'Kg-D07':return {width:4.1,height:2.46,px:1500,py:900,edge:0x939392,paint:gangnam,
      panels:[.492,4,0xe4e3df]}
    case 'Ko-X106':return {width:4.12,height:1.03,px:1920,py:480,paint:seoul,panels:[.68,4,0xd3d0c9]}
    case 'Kd-K245':return {width:3.84,height:.56,px:1536,py:224,paint:korailCapsule,
      bands:[[1.617,.746,0x68625c]],panels:[.96,4,0xe6e3de]}
  }
  if(line.code==='Kl')return uiBoard(st.stop)
  if(line.code==='Kc'&&gyeongui[st.stop.code])return {width:3.84,height:.56,px:1536,py:224,...gyeongui[st.stop.code],
    paint:(p,side,prev,next)=>korailCapsule(p,side,prev,next,st.stop)}
  return expressPlaque(line,st.stop)??metroCapsule(line.code,st.stop,dir)
}

// Commons, Seoul-metro-548-Gangdong-station-sign-20180915-082516.
// A fixed platform sign shows *both* branches. The moving train and PSD
// still display the selected route's next stop, 549 or P549.
function gangdong(p:Ctx,side:number,prev?:Stop,next?:Stop){
  const purple='#252252'
  p.fillStyle=purple;p.fillRect(0,0,640,576)
  p.fillStyle=white;p.fillRect(12,18,616,540)
  pill(p,90,74,108,108,54,purple)
  text(p,'548',144,128,48,87,white)
  text(p,'강  동',371,131,104,277)
  text(p,'Gangdong',320,240,54,407)
  text(p,'江东   カンドン',320,306,40,351,ink,500)
  p.fillStyle=ink;p.fillRect(12,359,616,3)
  const east=next?.code==='547'||prev&&prev.code!=='547'?-side:side
  for(const [ko,en,sub,o] of [
    ['천호','Cheonho','千户   チョンホ',-194],
    ['길동','Gil-dong','吉洞   キルトン',98],
    ['둔촌동','Dunchon-dong','遁村洞   トンチョンドン',238]
  ] as const){
    const x=320+east*o,c=ko===next?.name?ink:'#5a5960'
    text(p,ko,x,419,46,129,c);text(p,en,x,467,26,131,c)
    text(p,sub,x,503,18,124,c,500)
  }
  if(next)arrow(p,320-east*35,455,side,88,ink)
}

// 20260220 6호선 삼각지역 역명판 and Seoul-metro-729-Cheongdam-
// station-sign-20181123-105434. Keep Jayang's current name at 728.
function roundColumn(stop:Stop):Panel{
  const war=stop.code==='628',hue=war?ink:white
  return {width:.5,height:.8,px:400,py:640,paint(p,side,prev,next){
    p.fillStyle=war?'#252528':'#596525';p.fillRect(0,0,400,640)
    if(war){p.fillStyle=white;p.fillRect(5,14,390,612)}
    function number(x:number,y:number,r:number,s:string,tone:string){
      p.beginPath();p.arc(x,y,r,0,Math.PI*2)
      if(war){p.fillStyle=tone;p.fill()}
      else{p.strokeStyle=white;p.lineWidth=r*.064;p.stroke()}
      text(p,s,x,y+1,r*.86,r*1.74,white)
    }
    number(200,95,64,stop.code,'#bc7330')
    text(p,war?'삼각지':'청  담',200,226,91,301,hue)
    if(war)text(p,'(전쟁기념관)',200,301,55,331,hue)
    text(p,stop.en,200,war?364:315,43,309,hue,500)
    if(war)text(p,'(The War Memorial of Korea)',200,399,22,316,hue,500)
    text(p,war?'三角地   サムガクチ':'清潭   チョンダム',200,war?437:377,29,313,hue,500)
    const y=war?478:426
    p.strokeStyle=hue;p.lineWidth=2.7;p.beginPath()
    if(war)p.setLineDash([5,4])
    p.moveTo(7,y);p.lineTo(393,y);p.stroke();p.setLineDash([])
    if(war){pill(p,187,y-13,26,26,13,hue);pill(p,190,y-10,20,20,10,white)}
    else{p.fillStyle=white;p.fillRect(199,y,2,214)}
    if(next)arrow(p,200+side*171,war?y:y+41,side,34,hue)
    for(const [station,o] of [[prev,-side],[next,side]] as const){
      if(!station)continue
      const x=200+o*101,c=war&&station===prev?'#6a6568':hue
      number(x,war?478:472,war?23:31,station.code,c)
      text(p,station.name,x,war?536:548,35,175,c)
      text(p,station.en,x,582,21,173,c,500)
      text(p,readings[station.name]??'',x,609,15,174,c,500)
    }
  }}
}

// Turquoise sheet bent round the wide posts at Gongdeok, 20171103 and
// 20180516 경의중앙선 공덕역 역명판. The half of the next stop is in black.
function gongdeokColumn(stop:Stop):Panel{
  return {width:.5,height:.675,px:400,py:540,bend:true,paint(p,side,prev,next){
    p.fillStyle='#22aab4';p.fillRect(0,0,400,540)
    p.fillStyle='#4ac3c8';p.fillRect(12,14,376,512)
    const number=(x:number,y:number,r:number,s:string,c:string)=>{
      p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.strokeStyle=c;p.lineWidth=2.5;p.stroke()
      text(p,s,x,y+1,r*.8,r*1.66,c,500)
    }
    number(200,68,45,stop.code,ink)
    text(p,stop.name.split('').join('   '),200,165,78,250)
    text(p,stop.en,200,224,36,250,ink,500)
    text(p,readings[stop.name],200,264,28,250,ink,500)
    p.fillStyle=ink;p.fillRect(12,304,376,3);p.fillRect(199,304,3,222)
    for(const [near,o] of [[prev,-side],[next,side]] as const){
      if(!near)continue
      const x=200+o*96,c=near===next?ink:'#56696c'
      number(x,346,27,near.code,c)
      text(p,near.name,x,405,40,166,c);text(p,near.en,x,449,24,166,c,500)
      text(p,readings[near.name]??'',x,484,18,166,c,500)
      if(near===next)arrow(p,x+side*62,346,side,38,ink)
    }
  }}
}

// Seoul-metro-219-Samseong-station-sign-20180916-082816.jpg
function samseong(p:Ctx,side:number,prev?:Stop,next?:Stop){
  p.fillStyle=white;p.fillRect(0,0,400,600)
  pill(p,138,40,124,124,62,'#087639')
  text(p,'219',200,103,61,111,white)
  text(p,'삼  성',200,220,79,225)
  text(p,'(무역센터)',200,288,46,273)
  text(p,'Samseong',200,345,38,296)
  text(p,'(World Trade Center Seoul)',200,377,22,311)
  text(p,'三成   サムソン',200,415,29,211)
  p.strokeStyle=ink;p.lineWidth=2.4;p.setLineDash([4,3]);p.beginPath()
  p.moveTo(25,457);p.lineTo(375,457);p.stroke();p.setLineDash([])
  pill(p,190,447,20,20,10,ink);pill(p,193,450,14,14,7,white)
  for(const [stop,o] of [[prev,-side],[next,side]] as const){
    if(!stop)continue
    const x=200+o*98
    pill(p,x-5,452,10,10,5,ink)
    text(p,stop.name,x,500,36,154)
    text(p,stop.en,x,539,21,170)
    text(p,readings[stop.name],x,565,15,176)
  }
  if(next)arrow(p,200+side*162,457,side,34,ink)
}

// Commons, 20190323_온수역 7호선 역명판(1). Green sheet, black frame.
function onsu(p:Ctx,side:number,prev?:Stop,next?:Stop){
  p.fillStyle='#1c1e1c';p.fillRect(0,0,480,656)
  p.fillStyle='#4f8430';p.fillRect(9,9,462,638)
  const ring=(x:number,y:number,r:number,s:string)=>{
    p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.strokeStyle=white;p.lineWidth=r*.06;p.stroke()
    text(p,s,x,y+1,r*.88,r*1.74,white)
  }
  ring(240,92,60,'750')
  text(p,'온 수',165,212,86,190,white);text(p,'(성공회대입구)',352,222,33,190,white)
  text(p,'Onsu',160,288,44,130,white,500);text(p,'(Sungkonghoe Univ.)',334,288,24,206,white,500)
  text(p,'溫水',170,346,38,90,white,500);text(p,'(聖公會大入口)',310,346,25,174,white,500)
  p.fillStyle=white;p.fillRect(9,396,462,3);p.fillRect(239,396,3,251)
  for(const [stop,o] of [[prev,-side],[next,side]] as const){
    if(!stop)continue
    const x=240+o*115
    ring(x,446,30,stop.code)
    text(p,stop.name,x,520,46,214,white);text(p,stop.en,x,570,28,214,white,500)
    text(p,readings[stop.name]?.split('   ')[0]??'',x,610,23,200,white,500)
  }
  if(next)arrow(p,240+side*182,444,side,44,white)
}

// Upright board on the white pillars between the windows of Namwirye, from
// photograph 6320. A dotted line joins the two neighbours under the name.
function namwirye(p:Ctx,side:number,prev?:Stop,next?:Stop){
  const red='#b51f47',grey='#8d8f93'
  p.fillStyle=red;p.fillRect(0,0,400,704);p.fillStyle='#f3f3f4';p.fillRect(22,22,356,660)
  p.fillStyle=red;p.beginPath();p.arc(200,128,65,0,Math.PI*2);p.fill()
  text(p,'821',200,131,58,108,white)
  text(p,'남 위 례',200,274,84,282,ink);text(p,'Namwirye',200,348,40,250,ink,500)
  text(p,'南慰礼   ナムイレ',200,396,30,250,ink,500)
  p.strokeStyle=grey;p.lineWidth=4;p.setLineDash([4,7]);p.beginPath();p.moveTo(72,468);p.lineTo(328,468);p.stroke();p.setLineDash([])
  p.fillStyle='#f3f3f4';p.strokeStyle=ink;p.beginPath();p.arc(200,468,9,0,Math.PI*2);p.fill();p.stroke()
  for(const [stop,o] of [[prev,-side],[next,side]] as const){
    if(!stop)continue
    const x=200+o*80,c=stop===next?ink:grey
    p.fillStyle=c;p.beginPath();p.arc(x,468,20,0,Math.PI*2);p.fill();text(p,stop.code,x,469,18,34,white)
    text(p,[...stop.name].join(' '),x,546,42,140,c);text(p,stop.en,x,590,21,140,c,500)
    text(p,readings[stop.name]?.split('   ')[0]??'',x,620,18,130,c,500)
  }
  if(next)arrow(p,200+side*138,468,side,34,ink)
}

// Commons, Q69027_Gwangmyeongsageori_A01. The island towards Jangam.
function gwangmyeong(p:Ctx,side:number,prev?:Stop,next?:Stop){
  p.fillStyle='#1c1e1c';p.fillRect(0,0,480,800)
  p.fillStyle='#55812f';p.fillRect(14,14,452,772)
  const ring=(x:number,y:number,r:number,s:string,c:string)=>{
    p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.strokeStyle=c;p.lineWidth=r*.06;p.stroke()
    text(p,s,x,y+1,r*.95,r*1.74,c)
  }
  ring(240,142,72,'748',white)
  text(p,'광명사거리',240,278,88,400,white)
  text(p,'Gwangmyeongsageori',240,347,42,410,white,500);text(p,'光明사거리',240,402,46,300,white,500)
  p.fillStyle='#1c1e1c';p.fillRect(14,455,452,3);p.fillRect(239,455,3,331)
  for(const [stop,o] of [[prev,-side],[next,side]] as const){
    if(!stop)continue
    const x=240+o*115,c=stop===next?white:'#a9cf7c'
    ring(x,532,42,stop.code,c)
    text(p,stop.name,x,632,52,200,c);text(p,stop.en,x,690,33,200,c,500)
    text(p,readings[stop.name]?.split('   ')[0]??'',x,740,28,200,c,500)
  }
  if(next)arrow(p,240+side*190,532,side,40,white)
}

// Commons, 까치울역·춘의역 승강장 2012 and 부천종합운동장역 역명판. Lit sheets
// lie across the columns west of Onsu.
function bucheon(stop:Stop):Panel{
  return {width:.76,height:.51,px:720,py:480,bend:true,paint(p,side,prev,next){
    const label=(s:string,x:number,y:number,size:number,w:number,color=white,weight=600)=>{
      p.fillStyle=color;p.font=weight+' '+size+'px '+stationFont(false,s)
      p.textAlign='right';p.textBaseline='middle';p.fillText(s,x,y,w)
    }
    p.fillStyle='#55584a';p.fillRect(0,0,720,480)
    const glow=p.createLinearGradient(0,18,0,462)
    for(const [t,c] of [[0,'#6fa42a'],[.45,'#4f8a35'],[1,'#7bb02b']] as const)glow.addColorStop(t,c)
    p.fillStyle=glow;p.fillRect(18,18,684,444)
    const long=stop.name.length>4,edge=long?470:430
    label(stop.name,edge,138,long?74:82,430)
    label(stop.en,edge,200,31,400,white,500)
    label((readings[stop.name]??'').split('   ')[0],edge,239,28,400,white,500)
    text(p,stop.code,edge+38,104,28,64,white,500)
    if(next){
      p.fillStyle='#e7c33c';p.beginPath();const x=edge+46
      p.moveTo(x-side*12,132);p.lineTo(x+side*12,146);p.lineTo(x-side*12,160);p.fill()
    }
    for(const [other,o] of [[prev,-side],[next,side]] as const){
      if(!other)continue
      const x=o>0?672:316,c=other===next?white:'#a9bf94'
      label(other.name,x,356,44,270,c);label(other.en,x,396,23,270,c,500)
      label((readings[other.name]??'').split('   ')[0],x,425,21,270,c,500)
    }
  }}
}

export function columnPlaque(line:Line,st:Platform):Panel|undefined{
  if(line.code==='Ka'&&st.stop.code==='I111')return {width:.5,height:1,px:400,py:800,paint:incheonGreen(st.stop)}
  if(line.code==='K8'&&st.stop.code==='821')return {width:.5,height:.88,px:400,py:704,paint:namwirye}
  if(st.outside)return
  if(line.code==='Kd')return islandPlate(st.stop)
  if(line.code==='K2'&&st.stop.code==='219')return {width:.46,height:.69,px:400,py:600,paint:samseong}
  if(line.code.startsWith('K5')&&st.stop.code==='548'){
    return {width:.54,height:.486,px:640,py:576,paint:gangdong}
  }
  if(line.code==='K6'&&st.stop.code==='628'||line.code==='K7'&&st.stop.code==='729')return {...roundColumn(st.stop),bend:line.code==='K6'}
  if(line.code==='K7'&&st.stop.code==='748'&&st.side>0)return {width:.6,height:1,px:480,py:800,bend:true,paint:gwangmyeong}
  if(line.code==='K7'&&st.stop.code==='750')return {width:.76,height:1.04,px:480,py:656,bend:true,paint:onsu}
  if(line.code==='K7'&&['751','752','753'].includes(st.stop.code))return bucheon(st.stop)
  if(line.code==='Kc'&&st.stop.code==='K312')return gongdeokColumn(st.stop)
  return metroPillar(line,st)??columnSheet(line,st)
}

// Fixed concourse diagram. The two services and connections follow the
// public AREX chart, https://www.airportrailroad.com/train/normal/introduce.
// The orange line is passenger information, independent of player services.
const airportLinks:Record<string,[string,string][]>={
  A01:[['1호선','#164592'],['4호선','#2ca7cb'],['GTX-A','#892c66'],['경의선','#6cbba8']],
  A02:[['5호선','#8260a4'],['6호선','#b77233'],['경의중앙선','#6cbba8']],
  A03:[['2호선','#148850'],['경의중앙선','#6cbba8']],
  A04:[['6호선','#b77233'],['경의중앙선','#6cbba8']],
  A042:[['9호선','#b69c58']],
  A05:[['5호선','#8260a4'],['9호선','#b69c58'],['김포골드라인','#aa921d'],['서해선','#89af43']],
  A06:[['인천1호선','#73a8ca']],A07:[['인천2호선','#e18a21']]
}
const stackedNames:Record<string,string[]>={
  A04:['디지털','미디어','시티'],A071:['청라','국제도시'],A09:['공항','화물청사'],
  A10:['인천공항','1터미널'],A11:['인천공항','2터미널']
}
export function airportDiagram(p:Ctx,stops:Stop[],current:string){
  const blue='#057db9',orange='#ed8819'
  p.fillStyle=white;p.fillRect(0,0,2048,512)
  text(p,'공항철도',114,44,34,158)
  text(p,'Airport Railroad',323,45,23,219,ink,500)
  for(const [i,[local,en,col]] of [['일반열차','All-stop',blue],['직통열차','Express',orange]].entries()){
    const y=234+i*53
    p.fillStyle=col;p.fillRect(145,y-6,1817,12)
    pill(p,16,y-24,142,48,9,col)
    text(p,local,87,y-7,23,123,white);text(p,en,87,y+12,14,124,white,500)
  }
  stops.forEach((stop,i)=>{
    const {code,name}=stop,x=219+i*1743/(stops.length-1)
    const rows=stackedNames[code]??[name],hot=code===current
    const stationColor=hot?'#bb301c':ink
    rows.forEach((s,j)=>text(p,s,x,176-(rows.length-1-j)*38,34,124,stationColor))
    if(code==='A05'||code==='A10'||code==='A11'){
      const y=176-rows.length*38-9
      pill(p,x-56,y-19,112,38,6,ink)
      p.save();p.translate(x-32,y);p.fillStyle=white
      p.fill(new Path2D('M-2 -4V-14H2V-4L15 4V7L2 4V10L6 14H-6L-2 10V4L-15 7V4Z'))
      p.restore()
      text(p,code==='A05'?'GMP':'ICN',x+17,y,23,66,white)
    }else if(code==='A01'){
      p.strokeStyle=ink;p.lineWidth=2;p.strokeRect(x-37,88,74,49)
      text(p,'KTX',x,113,25,64,'#23417d')
    }
    const express=code==='A01'||code==='A10'||code==='A11'
    if(express||airportLinks[code]){
      const h=express?91:38
      pill(p,x-19,215,38,h,19,stationColor);pill(p,x-13,221,26,h-12,13,white)
    }else pill(p,x-7,227,14,14,7,white)
    if(hot){
      p.fillStyle=stationColor;p.fillRect(x-25,198,50,5)
    }
    for(const [j,[label,col]] of (airportLinks[code]??[]).entries()){
      const y=341+j*39
      pill(p,x-51,y-9,18,18,9,col)
      text(p,label,x+22,y,19,96,ink,500)
    }
  })
  p.strokeStyle='#79858e';p.lineWidth=2;p.strokeRect(1239,341,759,121)
  text(p,'직통열차는 서울역에서 인천공항까지 중간 정차역이 없습니다.',1618,380,23,692)
  text(p,'직통열차 이용 시 별도 승차권이 필요합니다.',1618,424,27,668,'#ae311e')
}
