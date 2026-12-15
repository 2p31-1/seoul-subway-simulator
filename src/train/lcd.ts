// Passenger information displays and original, locally drawn campaign art.
import {seoulLabel,stock} from '../seoul/stock.ts'
import {readings} from '../scene/signReadings.ts'
import {lineNine,lineNineMap} from './line-nine-lcd.ts'
import {gtx} from './gtx-lcd.ts'
import {dxLine} from './dx-lcd.ts'
import {lightRail} from './light-rail-lcd.ts'
import {transferDoors,transferPlatform,type Connection} from './passenger-transfer.ts'
import type {Network} from '../lines.ts'
import type {StopLabel} from './printing.ts'

import {type Ctx,campaign,white,ink,yellow,dot,label,localTime,metroLabel,path,rect,transferBadge} from './passenger-art.ts'
export {campaign,rect,label} from './passenger-art.ts'

// The right-hand LCD and the narrow LED over the gangway occupy two
// adjacent rectangles in the passenger texture. The shell and printer must
// agree about this split, including the opposite cab of set 245.
export function gangwayLed(code:string,number:string){
  return /^K[345]/.test(code)||code.startsWith('K2')&&/^2[05]45$/.test(number)
}

// Woojin set 519 at Gunja (7Xuj0rd0uHI) and set 510 on the way to
// Gwanghwamun (4l4nn5IjP1A). Keep these platform aliases line-specific.
const lineFiveAliases:Record<string,[string,string]>={
  '군자':['능동','Neung-dong'],
  '동대문역사문화공원':['DDP','DDP'],
  '광화문':['세종문화회관','Sejong Center'],
  '종로3가':['탑골공원','Tapgol Park']
}
export function gangwayBoard(p:Ctx,code:string,next:string,nextEn:string,door:number,
  arriving:boolean,english:boolean){
  const alias=code.startsWith('K5')?lineFiveAliases[next]:undefined
  const name=english?nextEn||next:next
  const caption=alias&&!name.includes('(')?name+'('+alias[english?1:0]+')':name
  rect(p,0,0,640,80,'#161b21')
  // The set 214 passage display (mPtTXbY8Wos) has green side indicators.
  // Sets on Lines 3 and 4 use the shared white indicator treatment.
  if(door&&arriving){
    const x=door<0?19:621,d=door<0?1:-1
    path(p,code.startsWith('K2')?'#90ff9a':'#ffffff',x,40,x+43*d,10,x+43*d,70)
  }
  const width=door&&arriving?491:601
  metroLabel(p,caption,320,42,58,'#ffec9a',width,600)
}

// Use simulation seconds since the last departure / approach / stop.
// Only upload a new atlas when the visible page changes.
const arrivalSequence=[2,3,4,5,6,7] // station, door, transfer, readings, station, door
const metropolitanApproach=[0,4,2,3,1,2,6]
const metropolitanTravel=[5,0,1,2,3,5]
const platformApproach=[0,1,2,4,0,2]
const lineFiveApproach=[0,1,2,4,0,2,7]
const lineNineCycle=[0,1,2,3,8,4,5,6,7]
export function passengerPage(code:string,elapsed:number,arriving:boolean){
  const t=Math.max(0,elapsed),line=code.slice(0,2)
  // Approximate dwell intervals from the Yongsan, Gangnam and Noryangjin
  // recordings. Align the first station page with the approach announcement.
  if(line==='K1'||line==='Kd'){
    if(!arriving&&t<9)return Math.floor(t/4.5)
    return arrivalSequence[Math.floor((arriving?t:t-9)/3.5)%arrivalSequence.length]
  }
  if(line==='K2'||line==='K3'){
    const sequence=arriving?metropolitanApproach:metropolitanTravel
    return sequence[Math.floor(t/3)%sequence.length]
  }
  if(arriving&&/^K[457]$/.test(line)){
    const sequence=line==='K5'?lineFiveApproach:platformApproach
    return sequence[Math.floor(t/3)%sequence.length]
  }
  if(line==='K9')return lineNineCycle[Math.floor(t/3.4)%lineNineCycle.length]
  if(line==='Ko')return Math.floor(t/4)%4
  if(line==='Kg')return arriving?(Math.floor(t/3)+1)%4:Math.floor(t/5)%2
  if(line==='Ka')return Math.floor(t/4)%2
  if(/^K[bjklmnp]$/.test(line))return Math.floor(t/3)%4
  if(/^K[cfhi]$/.test(line))return Math.floor(t/2.8)%24
  return Math.floor(t/(/^K[1-9]/.test(code)?3:6))%16
}

// 311x27 at Sungkyunkwan University (yJE1I0CW4UE) and Gyeongui–Jungang
// at Oksu (tUBS7Ol5Fuo). Two rows of amber station and red door indications
// are drawn underneath the dot matrix mask shared by the train's decals.
export function korailLed(p:Ctx,w:number,h:number,next:string,en:string,arriving:boolean,
  side:number,page:number,destination:string){
  const english=page%2===1
  const station=english?(en||next||destination).toUpperCase():next||destination
  const led='#d3e84b',orange='#ff932c'
  rect(p,0,0,w,h,'#141417')
  const y=side?h*.27:h*.5
  label(p,english?(arriving?'STATION':'NEXT'):arriving?'이 번 역':'다 음 역',.228*w,y,.44*h,led,w*.37,600)
  label(p,station,.688*w,y,.45*h,orange,w*.52,600)
  if(side){
    label(p,english?'DOOR':'내리실문',.228*w,h*.755,h*.43,led,w*.37,600)
    const cx=w*.682,dx=side<0?-w*.146:w*.146,cy=h*.755
    path(p,'#ff3032',cx-dx,cy-h*.105,cx+dx*.38,cy-h*.105,cx+dx*.38,cy-h*.205,
      cx+dx,cy,cx+dx*.38,cy+h*.205,cx+dx*.38,cy+h*.105,cx-dx,cy+h*.105)
  }
}

// Show only the selected service's calls on the moving strip (express trains
// pass the intermediate local stations). Station indices follow travel order.
export function strip(p:Ctx,stops:readonly StopLabel[],i:number,y:number,color:string,en=false){
  const start=Math.max(0,Math.min(i-2,stops.length-5))
  const window=stops.slice(start,start+5)
  rect(p,0,y-8,640,16,color)
  window.forEach((s,k)=>{
    const x=(k+.5)*640/window.length,active=k+start===i
    dot(p,x,y,active?16:11,active?yellow:white);dot(p,x,y,7,ink)
    if(active)path(p,yellow,x-12,y-36,x+12,y-36,x,y-20)
    label(p,en?s.en:s.name,x,y+38,en?20:24,active?yellow:white,121)
  })
}
// The 312000 and Seoul Metro door displays show four calls, with the
// highlighted stop second on Line 1 and third on Line 2 when space allows.
function fourCalls(p:Ctx,stops:readonly StopLabel[],i:number,line:'K1'|'Kd'|'K2'|'K3',en:boolean){
  if(!stops[i])return
  const korail=line==='K1'||line==='Kd',light=line!=='K2'
  const text=korail?label:metroLabel
  const first=Math.max(0,Math.min(i-(korail?1:2),stops.length-4))
  const span=stops.slice(first,first+4),dx=640/span.length
  const y=korail?288:293,color=korail?line==='Kd'?'#e6b41e':'#212577':light?'#ba5617':'#43b43c'
  const bg=light?white:'#08090e',fg=light?ink:white
  rect(p,0,y-11,640,22,color)
  span.forEach((s,k)=>{
    const x=dx*(k+.5),active=first+k===i
    if(active&&k>0){
      for(let j=0;j<3;j++){
        const a=x-dx/2+22*(j-1)
        path(p,line==='Kd'?white:yellow,a-8,y-8,a+2,y-8,a+10,y,a+2,y+8,a-8,y+8,a,y)
      }
    }
    dot(p,x,y,20,bg)
    dot(p,x,y,18,active?yellow:white)
    text(p,s.code,x,y+1,15,ink,33)
    text(p,korail||!en?s.name:s.en||s.name,x,korail?322:335,korail?21:24,
      active&&!korail?light?color:yellow:fg,dx-24)
    if(korail)text(p,s.en,x,343,15,fg,dx-24,500)
  })
}

// Yongsan (KwMqnVzstEk) and Guseong (W8O1hK-9WRw). The active stop
// occupies the second circle. The two fleets swap the ad and passenger
// panels. The opening side belongs to the stop and never to the ad's side.
function korailPanel(p:Ctx,line:'K1'|'Kd',stops:readonly StopLabel[],i:number,next:string,destination:string,
  side:number,arriving:boolean,page:number,service:string){
  const stop=stops[i],links=stop?.transfers??[],bundang=line==='Kd'
  const badge=bundang?'#e7b21a':'#212577',red='#b62240'
  const destEn=stops.find(s=>s.name===destination)?.en
  const summary=page<2,headline=!arriving&&summary
  // Sinchang K1913 (BkeQf-1395Y, 00:46) and Dongincheon limited
  // express (A4MwjNZlwVE, 00:27). A local using express tracks is
  // still a local. The green Seoul service follows the printed map key.
  const tag=service.startsWith('일반')?'':service.includes('특급')?'(특급)':service.includes('급행')?'(급행)':''
  const tagColor=service==='서울 급행'?'#238044':'#cd3727'
  rect(p,0,0,640,360,white)
  path(p,'#eceff8',0,0,640,0,640,124,340,48,0,85)
  label(p,'KORAIL',554,33,27,'#212577',125,850)
  const width=headline?Math.min(tag?248:344,(destination.length+1)*69):tag?152:215
  const x=headline?320-width*.5-(tag?137:65):44,y=headline?175:39,r=headline?48:25
  dot(p,x,y,r,badge)
  label(p,bundang?'수인분당':'1호선',x,y+2,r*.61,white,r*1.66)
  const destX=headline?(tag?295:367):(tag?151:184)
  label(p,destination+'행',destX,headline?151:26,headline?69:30,ink,width)
  if(destEn)label(p,'For '+destEn,destX,headline?213:54,headline?35:19,ink,width,500)
  if(tag)label(p,tag,headline?destX+width/2+90:270,headline?160:26,headline?53:25,tagColor,headline?156:82)
  if(headline)return
  const secondary=page===5?readings[next]?.split(/\s{2,}/):undefined
  const transfer=(page===4||page===5&&!secondary?.length)&&links.length>0
  const terminal=arriving&&page===7&&i===stops.length-1&&i>=0
  const door=!terminal&&side&&(page===3||page===7||summary)
  label(p,next,320,summary?104:transfer||door||terminal?115:136,summary?62:68,ink,560)
  if(terminal){
    label(p,'이번 역은',166,191,37,ink,166,550)
    label(p,'종착역',321,191,41,red,129)
    label(p,'입니다',471,191,37,ink,142,550)
    label(p,'This stop is the last station.',320,234,26,ink,518,500)
  }else if(secondary?.length){
    secondary.forEach((value,k)=>label(p,value,320,191+36*k,32,ink,560,550))
  }else if(summary||!door&&!transfer){
    label(p,stop?.en||'',320,summary?154:199,summary?30:40,ink,570,550)
  }
  if(door){
    const left=side<0,dir=left?'왼쪽':'오른쪽'
    const english='Doors open on the '+(left?'left':'right')
    if(summary)label(p,page===1?english:'내리실 문은 '+dir+'입니다',320,198,33,red,530)
    else{
      label(p,'내리실 문은',176,186,40,ink,205,550)
      label(p,dir,362,186,44,red,132)
      label(p,'입니다',512,186,40,ink,124,550)
      label(p,english,320,232,26,ink,526,500)
    }
    const edge=left?22:618,step=left?21:-21
    path(p,red,edge,198,edge+step,184,edge+step,212)
  }
  if(summary||transfer){
    const dx=Math.min(300,598/Math.max(1,links.length))
    links.forEach((id,k)=>{
      const cx=320+dx*(k-(links.length-1)/2),name=seoulLabel(id)
      if(summary){
        transferBadge(p,id,cx-dx/2+22,243,20)
        label(p,page===1?name.en:name.name,cx+21,243,25,ink,dx-49)
      }else{
        const radius=Math.min(42,dx*.22)
        const color=stock[id]?.[2]??badge
        transferBadge(p,id,cx-dx/2+radius+4,209,radius)
        label(p,name.name,cx+radius,193,39,color,dx-radius*2-11)
        label(p,name.en,cx+radius,231,23,ink,dx-radius*2-11,550)
      }
    })
  }
  fourCalls(p,stops,i,line,page%2===1)
}

// The retrofitted 321000, Gyeongchun and Gyeonggang sets repeat one feed
// across *both* aisle monitors. See Mangwoo (BWuIm-UozYc), 61a-1gc26 and
// 61a-1gg09. An independent yellow/green footer survives the ad cut.
function korailTicker(p:Ctx,stop:StopLabel|undefined,next:string,destination:string,side:number,
  arriving:boolean,page:number,ad:number,doors:Connection[],seohae:boolean,now?:number){
  const english=page%2===1,links=stop?.transfers??[],slot=page%8
  const transfer=links.length>0&&slot>=4,door=side!==0&&!transfer&&slot%4>=2
  let key=english?(arriving?'Station':'Next'):arriving?'이번역':'다음역'
  let value=english?stop?.en||next:next
  if(door){
    key=english?'Door':'내리실문'
    value=english?(side<0?'LEFT':'RIGHT'):side<0?'왼 쪽':'오른쪽'
  }else if(transfer){
    key=english?'Transfer':'환승'
    const id=links[(Math.floor(page/8)*2+Math.floor((slot-4)/2))%links.length]
    const route=seoulLabel(id),position=doors.find(d=>d.code===id)?.position
    const name=english?route.en:route.name
    value=position?name+' '+position:name
  }
  for(const x of [0,640]){
    p.save();p.translate(x,0)
    // Seohae set 391G11–18: two door-mounted screens with a separate
    // clock and English station names on their own (2CYlpgcIr9M).
    const top=seohae?33:0
    p.save();p.translate(0,top)
    campaign(p,ad,640,274-top)
    p.restore()
    rect(p,0,274,640,86,'#131418')
    if(seohae){
      rect(p,0,0,640,top,'#131418')
      if(now!==undefined)label(p,localTime(now,true),320,17,23,white,205)
    }
    if(!arriving&&!slot)label(p,destination+'행',320,318,60,'#82f048',597)
    else if(seohae&&english&&!transfer&&!door)label(p,value,320,317,58,'#65ed49',606)
    else{
      const keyWidth=door||transfer?227:190
      const split=value.length>9?keyWidth+14:282
      label(p,key,split-keyWidth/2-8,317,54,'#ffdd51',keyWidth-20)
      label(p,':',split,317,50,'#ffdd51',15)
      const width=Math.min(610-split,Math.max(169,value.length*49))
      label(p,value,split+16+width/2,317,58,'#65ed49',width)
    }
    p.restore()
  }
  rect(p,632,0,16,360,'#121416')
}

// Earlier Line 2 aisle units, e.g. Jamsilsaenae (qEYiD_ZRFJ8). The 4:3
// screens run the same video and a single bilingual yellow caption.
function metroTicker(p:Ctx,stop:StopLabel|undefined,next:string,ad:number,incheon:boolean,english:boolean,arriving:boolean){
  const caption=stop?.en?next+'('+stop.en+')':next
  for(const x of [0,640]){
    p.save();p.translate(x,0)
    campaign(p,ad,640,288)
    rect(p,0,288,640,72,'#10171a')
    // Incheon 1017, Singeomdanjungang (cpOWrmK3hys). The door arrow
    // is a separate red lamp on the housing, not part of the LCD.
    if(incheon&&!english){
      label(p,arriving?'이번역 :':'다음역 :',141,325,49,'#6bde62',205)
      label(p,next,419,325,50,'#fbf076',328)
    }else metroLabel(p,incheon?stop?.en||next:caption,320,325,52,'#f4ee72',614)
    p.restore()
  }
  rect(p,632,0,16,360,'#121416')
}

// Gangnam (B33AjuvCv4U, 00:04–00:22). The right-hand ad keeps playing.
// Suseo (Ll-mICu7-QQ, 00:03–00:28) uses a yellow-to-white variant.
function fourStopPanel(p:Ctx,line:'K2'|'K3',stops:readonly StopLabel[],i:number,next:string,dest:string,
  side:number,arriving:boolean,page:number){
  const label=metroLabel
  const stop=stops[i],links=stop?.transfers??[],light=line==='K3'
  const color=light?'#b85811':'#329733',fg=light?ink:white
  const phase=page%4,en=phase%2===1
  if(light){
    const bg=p.createLinearGradient(0,0,0,202)
    bg.addColorStop(0,'#edc625');bg.addColorStop(1,white)
    p.fillStyle=bg;p.fillRect(0,0,640,360)
  }else rect(p,0,0,640,360,'#08090e')
  rect(p,0,0,640,7,color)
  path(p,color,412,4,640,4,640,44,455,44)
  label(p,'서울교통공사',83,30,18,fg,135)
  label(p,dest,536,24,26,white,166)
  if(phase===3&&links.length){
    label(p,'환승',320,56,36,fg)
    label(p,'Transfer',320,94,25,fg)
    const h=Math.min(75,144/links.length)
    links.forEach((id,k)=>{
      const y=186+h*(k-(links.length-1)/2),name=seoulLabel(id)
      rect(p,49,y-h*.4,542,h*.8,stock[id]?.[2]??ink,h*.4)
      transferBadge(p,id,320,y,h*.49)
      label(p,name.name,167,y,h*.49,white,188)
      label(p,name.en,472,y,h*.42,white,188)
    })
  }else if(side&&(phase===2||phase===3)){
    const left=side<0
    label(p,'내리실 문은',159,139,49,fg,251)
    label(p,left?'왼쪽':'오른쪽',370,137,56,light?color:yellow,164)
    label(p,'입니다',529,139,49,fg,144)
    label(p,'Doors open on the '+(left?'left':'right'),320,205,34,fg)
  }else{
    label(p,en?(arriving?'This stop':'Next stop'):arriving?'이번역':'다음역',320,63,34,fg)
    dot(p,101,143,57,color)
    label(p,stop?.code||line[1],101,145,37,white,98)
    label(p,en?stop?.en||next:next,390,145,en?58:75,fg,434)
    const languages=page===4?readings[next]?.split(/\s{2,}/):undefined
    if(languages?.length){
      languages.forEach((word,k)=>label(p,word,320,204+34*k,30,fg,565,550))
    }else label(p,en?next:stop?.en||'',320,227,36,fg,572,550)
  }
  fourCalls(p,stops,i,line,en)
}

// Fixed public route diagram on Line 2. The ring is not the list of
// remaining calls (a short-turn or branch run only selects its highlight).
function lineTwoMap(p:Ctx,network:Network,active:StopLabel,dest:string){
  const ring=network.K2.stops
  const stations=ring[0].code===ring.at(-1)?.code?ring.slice(0,-1):ring
  const mid=Math.ceil(stations.length/2)
  const green='#57b735'
  rect(p,0,0,640,360,'#090f17')
  rect(p,0,0,640,6,green)
  path(p,green,424,4,640,4,640,42,457,42)
  metroLabel(p,dest,538,23,21,white,167)
  const stop=(s:StopLabel,x:number,y:number,angle:number)=>{
    const selected=s.code===active.code
    dot(p,x,y,selected?10:6,selected?yellow:s.transfers?.length?white:'#c6d97a')
    dot(p,x,y,selected?4:2,'#1c391d')
    p.save();p.translate(x,y);p.rotate(angle)
    metroLabel(p,s.name,32,-6,selected?16:13,selected?yellow:white,54,600)
    p.restore()
  }
  rect(p,26,105,568,6,green)
  rect(p,26,274,568,6,green)
  for(const x of [26,588])rect(p,x,106,6,171,green)
  stations.forEach((s,j)=>{
    const top=j<mid,n=top?mid:stations.length-mid
    const x=29+562*(top?j:stations.length-1-j)/(n-1),y=top?108:277
    const branch=s.code==='211'?network.K2S:s.code==='234'?network.K2D:undefined
    if(branch){
      const z=top?181:209,sign=top?1:-1
      rect(p,x-2,Math.min(y,z),4,Math.abs(z-y),green)
      const dx=36
      rect(p,x,z-2,dx*(branch.stops.length-1)*sign,4,green)
      branch.stops.forEach((v,k)=>{if(k)stop(v,x+dx*sign*k,z,top?-.88:.88)})
    }
    stop(s,x,y,top?-.94:.94)
  })
}

function routeDiagram(p:Ctx,stops:readonly StopLabel[],i:number,dark=false){
  // The schematic is restricted to this service. Gangdong must never point
  // to the Hanam branch on a Macheon train, or vice versa.
  if(!dark)rect(p,0,18,640,342,'#f7f7fa')
  const n=Math.max(1,Math.ceil(stops.length/(dark?4:3)))
  const dx=556/Math.max(1,n-1),dy=dark?77:111
  for(let j=0;j<stops.length;j++){
    const row=Math.floor(j/n),k=j%n,s=stops[j]
    const dir=row%2?-1:1,x=320+dir*(k-(n-1)/2)*dx,y=(dark?88:105)+row*dy
    const color=dark?'#97a649':j<i?'#c9c8ca':'#9668bd'
    const active=j===i
    if(j+1<stops.length){
      if(k===n-1)rect(p,x-3,y,6,dy,color)
      else rect(p,x,y-3,dx*dir,6,color)
    }
    dot(p,x,y,active?12:8,color)
    dot(p,x,y,active?9:6,active?yellow:s.transfers?.length?'#ffce73':white)
    p.save();p.translate(x+4,y-16);p.rotate(dark?-.61:-.81)
    label(p,s.name,13,0,active?17:14,dark?(active?yellow:white):(active?'#621b98':ink),57)
    p.restore()
  }
}

// Dongjak on set 450 (JFPudC1PYYY, 00:07–00:28) has the same six-call
// strip and capsule as Line 5. Only the latter shows the branch diagram.
function sixStopPanel(p:Ctx,line:'K4'|'K5',stops:readonly StopLabel[],i:number,next:string,destination:string,
  side:number,stopped:boolean,near:boolean,page:number){
  const label=metroLabel
  const stop=stops[i],links=stop?.transfers??[],color=line==='K4'?'#77b7e1':'#a27acc'
  const phase=page%4
  const map=line==='K5'&&!stopped&&!near&&phase===3
  if(map)routeDiagram(p,stops,i)
  rect(p,0,0,640,15,color)
  path(p,color,513,12,640,12,640,41,536,41)
  label(p,destination+'행',582,23,20,white,93)
  if(map)return
  // The end of the approach sequence shows a crossed-out train door
  // above a bilingual station notice (AtS9SYdDJV4, 01:27).
  if(line==='K5'&&page===7){
    const alias=lineFiveAliases[next]?.[0],name=alias?next+'('+alias+')':next
    dot(p,320,148,92,'#df3b27')
    dot(p,320,148,78,'#26272d')
    for(const x of [266,322]){
      rect(p,x,92,52,110,'#e5e7ee',6)
      rect(p,x+9,102,34,53,'#303744',7)
      rect(p,x,174,52,10,color)
    }
    path(p,'#df3b27',247,93,261,79,393,203,379,217)
    label(p,'이번 역은',89,278,31,white,129)
    label(p,name,334,278,34,yellow,328)
    label(p,'입니다',565,278,31,white,115)
    label(p,'This Stop is '+(stop?.en||next),320,321,27,white,574,500)
    return
  }
  const first=Math.max(0,Math.min(i-4,stops.length-6))
  const span=stops.slice(first,first+6),dx=542/Math.max(1,span.length-1)
  if(span.length>1)rect(p,49,273,542,8,color)
  span.forEach((s,k)=>{
    const active=first+k===i,x=span.length===1?320:49+k*dx
    dot(p,x,277,18,white)
    dot(p,x,277,16,active?yellow:color)
    label(p,s.code,x,278,14,active?ink:white,29)
    label(p,s.name,x,312,20,active?yellow:white,95)
    label(p,s.en,x,336,13,active?yellow:white,92,500)
  })
  if(phase===1&&links.length){
    label(p,'환승',320,55,33)
    const h=Math.min(65,155/links.length)
    links.forEach((id,j)=>{
      const y=159+(j-(links.length-1)*.5)*h,c=stock[id]?.[2]??ink
      rect(p,0,y-h*.37,640,h*.74,c)
      transferBadge(p,id,320,y,h*.46)
      label(p,seoulLabel(id).name,179,y,h*.51,white,194)
      label(p,seoulLabel(id).en,467,y,h*.43,white,193)
    })
  }else if((phase===2||phase===1&&!links.length)&&side){
    label(p,'내리실 문은',193,129,42,white,205)
    label(p,side<0?'왼쪽':'오른쪽',370,129,44,yellow,131)
    label(p,'입니다',509,129,42,white,132)
    label(p,'Doors are on your '+(side<0?'left':'right'),320,188,34)
  }else{
    label(p,near||stopped?'이번역':'다음역',320,56,33)
    rect(p,0,133,640,43,color)
    rect(p,68,90,504,134,color,65)
    rect(p,76,98,488,118,white,59)
    dot(p,136,157,48,line==='K4'?'#217ab8':'#8756aa')
    label(p,stop?.code||line[1],136,159,36,white,84)
    label(p,next,364,139,52,ink,331)
    label(p,stop?.en||'',364,186,25,ink,319,550)
  }
}

// Vertical strips on Line 6 and the older Line 8 fleet (wAvtx0caH6Q,
// 00:02–00:17). The revised Line 7 page keeps the station above a route
// diagram or bilingual door message (48NcSGa1jCY, 00:06 and 01:11).
function verticalPanel(p:Ctx,line:'K6'|'K7'|'K8',stops:readonly StopLabel[],i:number,next:string,destination:string,
  side:number,stopped:boolean,near:boolean,page:number,doors:Connection[],now?:number){
  const label=metroLabel
  const stop=stops[i],links=stop?.transfers??[],phase=page%8,en=phase%4===1
  const dest=line==='K6'&&destination==='응암'?'응암순환':destination
  const color=line==='K6'?'#bb652d':stock[line][2]
  const bg=p.createLinearGradient(0,0,0,169)
  const seven=line==='K7'
  bg.addColorStop(0,seven?'#172217':'#163560');bg.addColorStop(1,'#11151b')
  p.fillStyle=bg;p.fillRect(0,0,640,360)
  if(seven){
    label(p,near||stopped?'이번 역':'다음 역',56,23,21,white,102)
    links.slice(0,3).forEach((link,n)=>transferBadge(p,link,25+n*31,66,15))
  }else{
    label(p,'서울교통공사',70,26,16,white,118)
    label(p,en?'To '+(stops.find(s=>s.name===destination)?.en||destination):dest+' 행',313,30,39,white,326,550)
  }
  if(now!==undefined)label(p,localTime(now),580,29,31,white,104,500)
  // The train advances *up* the strip. Select by index rather than
  // station name to keep the two Eungam visits distinct.
  const first=Math.max(0,Math.min(i-1,stops.length-4))
  rect(p,510,65,12,295,color)
  stops.slice(first,first+4).forEach((s,k)=>{
    const active=first+k===i,y=316-76*k
    dot(p,516,y,active?7:4,active?yellow:white)
    const name=en?s.en:s.name
    label(p,name,580,y,22,active?yellow:white,108,500)
    s.transfers?.slice(0,3).forEach((id,n)=>transferBadge(p,id,493-n*25,y,12))
  })
  if(phase%4===2&&links.length){
    label(p,'환 승',98,167,48,white,158,500)
    label(p,'TRANSFER',98,225,29,white,154,500)
    const d=Math.min(123,223/links.length)
    links.forEach((id,k)=>{
      const x=304+d*(k-(links.length-1)*.5)
      transferBadge(p,id,x,178,d*.43)
      const position=doors.find(v=>v.code===id)?.position
      if(position)label(p,position,x,253,26,white,d-2)
    })
  }else if(seven){
    // Jayang (h8Xt3itfcJQ) is shown with the park name on the LCD.
    const park=next==='자양'&&stop?.code==='728'
    dot(p,145,70,35,color)
    label(p,stop?.code||'7',145,72,26,white,62)
    label(p,park?'자양(뚝섬한강공원)':next,312,51,41,white,247)
    label(p,park?'Jayang (Ttukseom Hangang Park)':stop?.en||'',312,92,24,white,247)
    if(side&&(near||stopped||phase%4===1)){
      label(p,'내리실 문은',108,217,33,white,177)
      label(p,side<0?'왼쪽':'오른쪽',254,215,39,'#59c9fb',111)
      label(p,'입니다',362,217,33,white,101)
      label(p,'Doors are on your '+(side<0?'LEFT':'RIGHT'),219,272,29,white,392)
    }else{
      p.save();p.translate(0,112);p.scale(.67,.69)
      routeDiagram(p,stops,i,true)
      p.restore()
    }
  }else if(!near&&!stopped&&phase>=6){
    const lines=['쾌적한 지하철을 위해','휴대전화는 진동으로','설정해 주세요.','동영상이나 음악을','감상하실 때에는','이어폰을 이용해 주세요.']
    for(let k=0;k<4;k++)label(p,lines[k+(phase-6)*2],210,108+60*k,36,white,379,500)
  }else{
    const soft='#cacdd0'
    label(p,en?'STATION':near||stopped?'이 번 역':'다 음 역',86,141,37,soft,147,500)
    label(p,en?stop?.en||next:next,296,141,56,'#fff26b',239,600)
    if(side){
      label(p,en?'DOOR':'내리실문',86,277,37,soft,146,500)
      label(p,en?(side<0?'LEFT':'RIGHT'):(side<0?'왼 쪽':'오 른 쪽'),296,277,54,'#4eb9ff',231,600)
    }
  }
}

// AREX 223, A2075 Seoul to Hongik Univ. The full diagram and five-stop
// views, door messages and the gangway ticker share an atlas. The service
// provides the stop order and transfers. The timing is an approximation.
// https://wmiraew.tistory.com/374
// https://www.youtube.com/watch?v=A2Oj4Jx2TTQ
const airportNames:Record<string,[string,string]>={
  서울역:['ソウル駅','首尔站'],공덕:['孔徳','孔德'],홍대입구:['弘大入口','弘大入口'],
  디지털미디어시티:['デジタル メディア シティ','数码媒体城'],마곡나루:['麻谷ナル','麻谷渡口'],
  김포공항:['金浦空港','金浦机场'],계양:['桂陽','桂阳'],검암:['黔岩','黔岩'],
  청라국제도시:['青羅 国際都市','青罗国际城'],영종:['永宗','永宗'],운서:['雲西','云西'],
  공항화물청사:['空港貨物 ターミナル','机场货运楼'],
  인천공항1터미널:['仁川 国際空港 1ターミナル','仁川机场 1号航站楼'],
  인천공항2터미널:['仁川 国際空港 2ターミナル','仁川机场 2号航站楼']
}
function airportPanel(p:Ctx,stops:readonly StopLabel[],i:number,next:string,dest:string,side:number,
  arriving:boolean,page:number,car:string,opened:number){
  const navy='#103574',accent='#007bbf',pale='#b0bdce',black='#15273e'
  const en=page%2===1,lang=page%4,stop=stops[i]
  const destination=stops.find(s=>s.name===dest)
  rect(p,0,0,1280,360,'#dbe4f4')
  rect(p,16,1,1248,55,navy,10)
  label(p,'A’REX',100,30,35,white,128,850)
  rect(p,175,10,2,38,white)
  label(p,en?'Car No.':'호차번호',220,18,13,white,72)
  label(p,car,220,39,22,white,72)
  rect(p,267,10,2,38,white)
  label(p,en?'To '+(destination?.en||dest):dest+'행',488,30,28,white,398)
  rect(p,735,10,230,36,'#dfebff',18)
  rect(p,978,10,262,36,'#dfebff',18)
  label(p,en?'Railroad Police   1588-7722':'범죄신고   1588-7722',850,29,18,navy,208)
  label(p,en?'Lost & Found   1599-7788':'콜센터 · 유실물   1599-7788',1109,29,18,navy,238)
  rect(p,16,66,1248,222,'#f4f7ff',11)
  const door=side<0?'왼쪽':'오른쪽',english=side<0?'left':'right'
  const arrival=arriving&&page%4<2
  if(arrival){
    label(p,en?'This stop':'이번 역은',231,135,43,black,276)
    label(p,en?stop?.en||next:next,724,135,67,accent,661)
    if(!en)label(p,'입니다',1138,136,43,black,163)
    label(p,en?next:stop?.en||'',640,193,30,black,650,550)
    if(side)label(p,en?'Doors open on the '+english:'내리실 문은 '+door+'입니다',640,249,35,navy)
  }else{
    const span=page%8>=4?5:stops.length
    const first=Math.max(0,Math.min(i-2,stops.length-span))
    const list=stops.slice(first,first+span)
    // The airport is always on the left of the diagram.
    const order=Object.keys(airportNames)
    const reverse=order.indexOf(stops[0]?.name??'')<order.indexOf(stops.at(-1)?.name??'')
    const dx=Math.min(244,1124/Math.max(1,list.length-1))
    const at=(n:number)=>640+(n-(list.length-1)/2)*dx*(reverse?-1:1)
    const left=Math.min(at(0),at(list.length-1)),width=dx*(list.length-1)
    rect(p,left,163,width,14,navy)
    if(i>first){
      const end=at(i-first)
      rect(p,Math.min(at(0),end),163,Math.abs(at(0)-end),14,pale)
    }
    list.forEach((call,k)=>{
      const x=at(k),active=k+first===i,done=k+first<i
      const c=active?accent:done?'#6a7997':black
      const translated=airportNames[call.name]?.[lang-2]
      const name=lang===1?call.en||call.name:translated??call.name
      const rows=lang===0?name.replace(/^(인천공항|공항화물|청라|디지털|김포)/,'$1 ').split(' '):name.split(' ')
      const lines=rows.length>3?[rows.slice(0,2).join(' '),rows.slice(2,-1).join(' '),rows.at(-1)!]:rows
      lines.forEach((line,j)=>label(p,line,x,136-(lines.length-1-j)*23,lang===1?18:21,c,dx-5))
      dot(p,x,170,active?22:17,active?accent:done?pale:navy)
      dot(p,x,170,13,white)
      if(/^(인천공항[12]|김포공항)/.test(call.name))label(p,'✈',x,170,18,navy,22)
      call.transfers?.slice(0,4).forEach((id,j)=>{
        const color=stock[id]?.[2]??navy,w=Math.min(dx-5,138)
        rect(p,x-w/2,195+j*21,w,19,color,9)
        const transfer=seoulLabel(id)
        label(p,lang===1?transfer.en:transfer.name,x,205+j*21,15,white,w-7)
      })
    })
  }
  // Keep the lamp swatches separate from the visible LED on the gangway.
  rect(p,0,300,1280,60,'#0a111a')
  const station=en?stop?.en||next:next
  label(p,station,640,330,47,white,724)
  if(side)label(p,side<0?'◀◀':'▶▶',side<0?158:1122,330,39,'#53ebc9',94)
  for(const s of [-1,1])rect(p,s<0?0:1220,300,60,60,opened===s?'#16ff85':'#626c75')
}

export function passenger(p:Ctx,code:string,stops:readonly StopLabel[],network:Network|undefined,
  next:string,destination:string,side:number,stopped:boolean,near:boolean,page:number,
  i=stops.findIndex(s=>s.name===next),now?:number,ad=Math.floor(page/4),car='',opened=0,vehicle='',serviceType='',
  speedKmh=0,remaining=Infinity){
  if(code==='Ke'){
    airportPanel(p,stops,i,next,destination,side,near||stopped,page,car,opened)
    return
  }
  const line=code.slice(0,2),color=network?.[code]?.color||stock[line]?.[2]||'#1356a7'
  // Keep branch displays local. Do not advertise Jamsil access on the
  // Seongsu shuttle or Incheon on a train for Sinchang.
  if(ad===0){
    if(line==='K1'&&stops.some(s=>s.name==='인천'))ad=4
    if(line==='Kd'&&stops.some(s=>s.name==='서울숲'))ad=5
    if(line==='K7'&&stops.some(s=>s.name==='자양'))ad=6
    if((line==='K2'||line==='K8')&&stops.some(s=>s.name==='잠실'))ad=7
  }
  if(/^K[bjklmnp]$/.test(line)){
    lightRail(p,line,{stops,lineStops:network?.[line]?.stops??stops,i,next,destination,side,arriving:near||stopped,page,ad,now,
      speed:speedKmh,remaining,vehicle})
    return
  }
  if(line==='Ko'){
    gtx(p,stops,network,i,next,destination,side,near||stopped,page,now,speedKmh)
    return
  }
  if(line==='Kg'){
    dxLine(p,stops,i,next,destination,side,page,network?.Kg?.stops)
    p.save();p.translate(640,0)
    campaign(p,ad,540,304)
    rect(p,540,0,100,360,'#122b54')
    rect(p,0,304,640,56,'#081936')
    label(p,'DX LINE',590,26,19,white,82)
    label(p,destination+'행',590,89,22,yellow,92)
    if(now!==undefined)label(p,localTime(now),590,214,26,white,87)
    label(p,near||stopped?'이번 역':'다음 역',89,332,31,white,144)
    label(p,page%2?stops[i]?.en||next:next,346,332,35,yellow,349)
    p.restore()
    return
  }
  const doors=transferDoors(code,stops,i,serviceType)
  const platform=!!stops[i]&&(near||stopped)&&(doors.length>0||!!car&&/^K[23457]$/.test(line))
  if(line==='Ka'||line==='K2'&&vehicle&&!gangwayLed(code,vehicle)){
    metroTicker(p,stops[i],next,ad,line==='Ka',page%2===1,near||stopped)
    return
  }
  if(line==='K4'||line==='K5'||line==='K6'||line==='K7'||line==='K8'){
    rect(p,0,0,1280,360,'#08090e')
    if(platform&&page===4&&line!=='K6'&&line!=='K8')transferPlatform(p,code,stops[i],doors,car,now)
    else if(line==='K4'||line==='K5')sixStopPanel(p,line,stops,i,next,destination,side,stopped,near,page)
    else verticalPanel(p,line,stops,i,next,destination,side,stopped,near,page,doors,now)
    p.save();p.translate(640,0)
    campaign(p,ad,640,gangwayLed(code,vehicle)?280:360)
    p.restore()
    return
  }
  if(line==='K9'){
    const express=code==='K9X'||serviceType==='급행'
    if(page===8&&network?.K9?.stops?.length){
      lineNineMap(p,network.K9.stops,next,destination,express,now)
      return
    }
    lineNine(p,stops,i,next,destination,side,stopped||near,page,
      express,now,doors,Number(car))
    p.save();p.translate(640,0)
    campaign(p,ad)
    p.restore()
    return
  }
  if(/^K[cfhi]$/.test(line)){
    korailTicker(p,stops[i],next,destination,side,near||stopped,page,ad,doors,line==='Ki',now)
    return
  }
  if(line==='K1'||line==='Kd'){
    p.save();p.translate(line==='Kd'?640:0,0)
    campaign(p,ad)
    p.restore()
    p.save();p.translate(line==='Kd'?0:640,0)
    if(platform&&page===6)transferPlatform(p,code,stops[i],doors,car,now)
    else korailPanel(p,line,stops,i,next,destination,side,near||stopped,page,serviceType)
    p.restore()
    rect(p,632,0,16,360,'#121416')
    return
  }
  const stop=stops[i],en=page%2===1
  // Interchange IDs are resolved by the network builder (e.g. distinguish
  // the two unrelated stations named 신촌).
  const links=stop?.transfers??[]
  const loop=code==='K2'&&stops.length>1&&stops[0].name===stops.at(-1)?.name
  const inner=loop&&[1,-42].includes(+stops[1].code- +stops[0].code)
  const dest=loop?(en?(inner?'Inner Circle':'Outer Circle'):(inner?'내선순환':'외선순환')):
    en?(stops.find(s=>s.name===destination)?.en??destination):destination+'행'
  if(line==='K2'||line==='K3'){
    if(line==='K2'&&page===5&&stop&&network?.K2?.stops?.length)lineTwoMap(p,network,stop,dest)
    else if(platform&&page===6)transferPlatform(p,code,stop,doors,car,now)
    else fourStopPanel(p,line,stops,i,next,dest,side,near||stopped,page)
    p.save();p.translate(640,0)
    campaign(p,ad,640,gangwayLed(code,vehicle)?280:360)
    p.restore()
    rect(p,632,0,16,360,'#121416')
    return
  }
  rect(p,0,0,1280,360,ink)
  rect(p,0,0,640,75,color)
  label(p,en?(near||stopped?'Now':'Next'):near||stopped?'이번 역':'다음 역',121,40,44,white,195)
  label(p,dest,443,40,40,white,337)
  if(stop?.code){
    dot(p,83,175,57,color);dot(p,83,175,50,white)
    label(p,stop.code,83,178,39,ink,95)
  }
  label(p,en?stop?.en||next:next,382,155,en?71:97,yellow,453,800)
  label(p,en?next:stop?.en||'',382,228,36,white,442,550)
  if(side){
    rect(p,0,278,640,82,'#10533e')
    label(p,en?'Doors open on the '+(side<0?'left':'right'):'내리실 문은 '+(side<0?'왼쪽':'오른쪽')+'입니다',320,322,42,white,565)
  }
  p.save();p.translate(640,0)
  if(!stopped&&!near&&page%4<2)campaign(p,Math.floor(page/4))
  else{
    rect(p,0,0,640,75,color)
    label(p,en?'Route information':'정차역 안내',320,40,41)
    strip(p,stops,i,149,color,en)
    if(links.length){
      label(p,en?'Transfer':'갈아타실 곳',105,282,30,white,167)
      const width=404/links.length
      let x=198
      for(const id of links){
        const c=network?.[id]?.color??stock[id]?.[2]??'#2577a1'
        rect(p,x,247,width-7,68,c,31)
        const name=seoulLabel(id)
        label(p,en?name.en:name.name,x+(width-7)/2,283,32,white,width-21)
        x+=width
      }
    }else label(p,en?'Watch your step':'내리실 때 발빠짐 주의',320,287,39,yellow,589)
  }
  p.restore()
  rect(p,632,0,16,360,'#121416')
}
