import type {Course,Platform} from '../course.ts'
import type {Line,Stop} from '../lines.ts'
import {displayLine} from '../identity.ts'
import {boardable} from '../seoul/network.ts'
import {stationFont} from './koreanSigns.ts'
import {readings} from './signReadings.ts'

type Ctx=CanvasRenderingContext2D
type Make=(id:string,w:number,h:number,draw:(p:Ctx)=>void,brightness?:number)=>string
type Pair={prev?:Stop,next?:Stop}
type IslandSigns=Partial<Record<`nine${''|'Far'}${'Local'|'Express'}${'Name'|'Header'|'Platform'}`|'nineLocalBand'|'nineExpressBand',string>>
/** Boarding guides round island columns, named after the hand of the express track. */
type GradeSigns=Partial<Record<'nineGradeLeft'|'nineGradeRight',string>>
const charcoal='#383939',white='#fffef8',red='#cc2534',gold='#d29c4c',ink='#1e2228',yellow='#ffce32'
const HALF=Math.PI*.5

// Names as photographed, not a live list of naming-rights contracts.
// Commons: 20250508 가양역 급행 역명판, 20250702 등촌역 역명판,
// 20250720 9호선 여의도역 역명판, 20230326 샛강역 역명판, 20230325 9호선 석촌역 역명판.
const suffix:Record<string,[string,string]>={
  905:['서울식물원','Seoul Botanic Park'],907:['부민병원','Bumin Hospital'],
  909:['강서대학교','Gangseo University'],915:['신한투자증권','Shinhan Securities'],
  916:['KB금융타운','KB Financial Town'],920:['현충원','National Cemetery'],
  933:['한솔병원','Hansol Hospital']
}
const extra:Record<string,string>={
  905:'麻谷渡口   マゴンナル',906:'阳川乡校   ヤンチョンヒャンギョ',907:'加阳   カヤン',
  910:'盐仓   ヨムチャン',914:'国会议事堂   ククェウィサダン',915:'汝矣岛   ヨイド',
  916:'赛江   セッカン',928:'三成中央   サムソンジュンアン',929:'奉恩寺   ポンウンサ'
}
const reading=(s:Stop)=>extra[s.code]??readings[s.name]??''
const fast=(s:Stop)=>boardable('K9X',s.name)

function text(p:Ctx,str:string,x:number,y:number,h:number,w:number,color=white,weight=600,align:CanvasTextAlign='center'){
  p.fillStyle=color;p.textAlign=align;p.textBaseline='middle'
  p.font=weight+' '+h+'px '+stationFont(false,str)
  p.fillText(str,x,y,w)
}
function circle(p:Ctx,x:number,y:number,r:number,color:string){
  p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.fillStyle=color;p.fill()
}
function arrow(p:Ctx,x:number,y:number,angle:number,size:number,color:string){
  p.save();p.translate(x,y);p.rotate(angle);p.scale(size,size)
  p.strokeStyle=color;p.lineWidth=.105;p.beginPath()
  p.moveTo(-.81,0);p.lineTo(.79,0);p.moveTo(.16,-.67);p.lineTo(.83,0);p.lineTo(.16,.67)
  p.stroke();p.restore()
}
function triangle(p:Ctx,x:number,y:number,side:number,size:number,color:string){
  p.fillStyle=color;p.beginPath();p.moveTo(x+size*side,y)
  p.lineTo(x-size*.64*side,y-size);p.lineTo(x-size*.64*side,y+size);p.fill()
}
function badge(p:Ctx,x:number,y:number,r:number,code:string){
  circle(p,x,y,r,white);circle(p,x,y,r-.052*r,gold)
  text(p,code,x,y+1,r*.84,r*1.73)
}
function express(p:Ctx,x:number,y:number,w:number){
  p.fillStyle=red;p.fillRect(x-w/2,y-w/2,w,w)
  text(p,'급행',x,y-w*.14,w*.38,w*.9)
  text(p,'Express',x,y+w*.2,w*.205,w*.9)
}

// Phase 1 uses the same pale ceramic panel as the wall. The station code
// and small triangle sit on the side of the departing train.
function ceramic(p:Ctx,s:Stop,{prev,next}:Pair,sign:number){
  p.fillStyle='#eeeae5';p.fillRect(0,0,1024,512)
  const side=next?sign:-sign,alt=suffix[s.code]
  const w=Math.min(568,s.name.length*134),sub=alt?Math.min(338,(alt[0].length+1)*56):0
  const l=512-side*37-Math.min(761,w+sub)/2
  const width=alt?Math.min(w,761-sub):w
  const codeX=side>0?l+width+sub+49:l-49
  text(p,s.code,codeX,63,43,88,ink,500)
  triangle(p,codeX+side*39,163,side,18,ink)
  text(p,s.name,l+width/2,110,137,width,ink,500)
  if(alt)text(p,'('+alt[0]+')',l+width+sub*.5,141,68,sub,ink,500)
  const anchor=side>0?l:l+width+sub,align=side>0?'left':'right'
  text(p,s.en+(alt?' ('+alt[1]+')':''),anchor,219,48,760,ink,500,align)
  text(p,reading(s),anchor,274,37,756,ink,500,align)
  for(const [stop,d,color] of [[prev,-sign,'#838385'],[next,sign,ink]] as const){
    if(!stop)continue
    const long=stop.code==='905',x=512+d*(long?290:353)
    text(p,stop.name+(long?' ('+suffix[stop.code][0]+')':''),x,385,64,long?415:290,color,500)
    text(p,stop.en,x,439,34,long?414:291,color,500)
    text(p,reading(stop),x,479,25,long?408:295,color,500)
  }
}

// Commons: 20260830 봉은사역 역명판 (phase 2) and 20230325 9호선 석촌역
// 역명판 (phase 3). Express badges indicate a call, even on a local train.
function illuminated(p:Ctx,s:Stop,{prev,next}:Pair,side:number){
  p.fillStyle='#373735';p.fillRect(0,0,1024,512)
  const alt=suffix[s.code],w=Math.min(542,s.name.length*93),sub=alt?179:0
  const l=512-(w+sub+(fast(s)?191:115))*.5
  badge(p,l+51,79,49,s.code)
  if(fast(s))express(p,l+139,80,61)
  const start=l+(fast(s)?191:115)
  text(p,s.name,start+w/2,80,96,w)
  if(alt)text(p,'('+alt[0]+')',start+w+sub/2,101,42,sub)
  text(p,s.en+(alt?' ('+alt[1]+')':''),512,168,51,814)
  text(p,reading(s),512,222,36,862,white,500)
  p.strokeStyle=white;p.lineWidth=8;p.setLineDash([6,6])
  p.beginPath();p.moveTo(89,281);p.lineTo(935,281);p.stroke();p.setLineDash([])
  circle(p,512,281,19,white);circle(p,512,281,15,charcoal);circle(p,512,281,11,white)
  if(next)arrow(p,512+side*394,281,side>0?0:Math.PI,41,white)
  for(const [stop,d] of [[prev,-side],[next,side]] as const){
    if(!stop)continue
    const x=512+d*238
    circle(p,x,281,10,white)
    const w=Math.min(334,stop.name.length*54)
    if(stop===next)badge(p,x-w/2-30,349,25,stop.code)
    else{
      p.strokeStyle=white;p.lineWidth=2;p.beginPath();p.ellipse(x-w/2-31,349,28,23,0,0,Math.PI*2);p.stroke()
      text(p,stop.code,x-w/2-31,349,22,46)
    }
    text(p,stop.name,x+9,348,57,w,white,stop===next?700:500)
    text(p,stop.en,x,405,40,420)
    text(p,reading(stop),x,457,28,443,white,500)
  }
}

// Separate door strips on the islands. At shared stops, e.g. Yeouido,
// the red upper strip shows the two express calls and skips local stops.
// The words are printed on the head itself, so the ground stays clear.
// https://commons.wikimedia.org/wiki/File:20250601_9호선_여의도역_스크린도어.jpg
function lintel(p:Ctx,s:Stop,local:Pair,rapid:Pair,side:number,split:boolean,isExpress:boolean){
  const both=!split&&fast(s),pair=isExpress&&split?rapid:local
  if(both){
    p.fillStyle=red;p.fillRect(0,0,960,51)
    text(p,'급행  Express',480,27,31,218)
    if(rapid.prev)text(p,rapid.prev.name,480-324*side,27,30,262)
    if(rapid.next){
      text(p,rapid.next.name,480+324*side,27,32,262)
      triangle(p,480+168*side,25,side,10,white)
    }
    p.fillStyle='#e6e8e8'
    for(const d of [-1,1])p.fillRect(480+d*290-150,60,300,2)
  }else if(isExpress)express(p,480,25,49)
  const y=both||isExpress?86:64
  text(p,s.name,480,y,47,302)
  text(p,s.code,480-179*side,y,22,52,white,500)
  text(p,s.en,480,y+43,26,305,white,500)
  for(const [stop,d] of [[pair.prev,-side],[pair.next,side]] as const){
    if(!stop)continue
    const x=480+324*d,col=stop===pair.next?white:'#a4a7a9'
    text(p,stop.name,x,y,34,235,col)
    text(p,stop.en,x,y+36,22,234,col,500)
    if(stop===pair.next)triangle(p,480+d*186,y,side,10,isExpress?'#fa4452':'#f3c23a')
  }
}

// Number ranges are limited to photographed approaches. Generic staircases
// without a surveyed number show only exit and transfer information.
// https://platfrom.tistory.com/entry/가양역서울
// https://www.youtube.com/watch?v=3AtYkI4Ha9A&t=56s
function exit(p:Ctx,s:Stop,links:Line[]){
  p.fillStyle=charcoal;p.fillRect(0,0,1440,256)
  if(s.code==='907'){
    arrow(p,109,80,-HALF,58,white)
    for(const [x,n] of [[278,'2'],[440,'9']] as const){
      p.fillStyle=yellow;p.fillRect(x-49,31,98,98)
      text(p,n,x,85,82,85,ink)
    }
    text(p,'~',359,80,57,55,yellow)
    // Lift pictogram next to the exit range.
    p.fillStyle=white;p.fillRect(690,57,69,63)
    p.fillStyle=charcoal;p.fillRect(696,63,57,51)
    for(const x of [709,724,739]){
      circle(p,x,76,5,white)
      p.fillStyle=white;p.fillRect(x-5,83,10,23)
    }
    arrow(p,713,37,-HALF,17,white);arrow(p,736,37,HALF,17,white)
    text(p,'나가는 곳',1048,82,85,359,yellow)
    p.fillStyle=yellow;p.fillRect(1241,31,3,98)
    text(p,'Exit',1315,53,44,109,yellow)
    text(p,'出口',1315,107,39,109,yellow)
    return
  }
  const range:Record<string,[string,string]>={902:['1','4'],933:['1','8']}
  const numbers=range[s.code]
  const y=128
  arrow(p,105,y,-HALF,82,white)
  if(numbers){
    for(const j of [0,1]){
      const x=276+j*194
      p.fillStyle=yellow;p.fillRect(x-61,67,122,122)
      text(p,numbers[j],x,131,101,105,ink)
    }
    text(p,'~',373,129,62,56,yellow)
  }
  if(!numbers){
    if(!links.length){
      text(p,'나가는 곳',626,131,145,684,yellow)
      p.fillStyle=yellow;p.fillRect(1021,40,4,176)
      text(p,'Exit',1217,84,81,257,yellow)
      text(p,'出口',1217,182,64,249,yellow)
      return
    }
    const x=388
    text(p,'나가는 곳',x,129,108,381,yellow)
    p.fillStyle=yellow;p.fillRect(x+220,63,3,128)
    text(p,'Exit',x+313,95,55,154,yellow)
    text(p,'出口',x+313,162,45,149,yellow,500)
  }
  if(links.length){
    const x=numbers?763:955
    text(p,'갈아타는 곳',x,95,63,302)
    text(p,'Transfer',x,168,42,312,white,500)
    const start=x+177,step=Math.min(180,(1430-start)/links.length)
    links.forEach((line,j)=>{
      const cx=start+step*(j+.5),r=Math.min(76,step*.45)
      circle(p,cx,128,r,line.color)
      text(p,displayLine(line.code).short,cx,128,r*1.15,r*1.77)
    })
  }
}
function platform(p:Ctx,pair:Pair,last:Stop,express:boolean){
  p.fillStyle=charcoal;p.fillRect(0,0,1280,256)
  p.fillStyle=express?red:'#535453';p.fillRect(0,0,243,256)
  const n=pair.next
  text(p,express?'급행':'일반',121,98,82,208)
  text(p,express?'Express':'Local',121,187,41,215)
  const via=n&&n.code!==last.code
  text(p,n?(via?n.name+' · ':'')+last.name+' 방면':'내리는 곳',755,84,83,940)
  text(p,n?'For '+(via?n.en+' · ':'')+last.en:'Alighting only',755,179,45,935,white,500)
}

// Two screens beside each other over the doors of the later phases: the next
// two trains on blue and a moving picture. Photos 33792, 33798 and 33773.
function screens(p:Ctx,last:Stop){
  p.fillStyle='#14171a';p.fillRect(0,0,372,192);p.fillRect(396,0,372,192)
  const sky=p.createLinearGradient(0,0,0,110)
  sky.addColorStop(0,'#1d86c8');sky.addColorStop(1,'#0c3f78')
  p.fillStyle=sky;p.fillRect(8,8,356,92)
  p.fillStyle='#07111c';p.fillRect(8,100,356,84)
  text(p,'이번 열차',18,25,18,120,'#ffe06a',600,'left')
  text(p,last.name,186,62,46,330)
  text(p,'다음 열차',18,113,18,120,'#ffe06a',600,'left')
  text(p,last.name,186,144,40,330)
  p.fillStyle='#d8a13c';p.fillRect(20,172,332,4)
  for(const [x,color] of [[60,'#58d35c'],[186,'#58d35c'],[312,'#e4444a']] as const)circle(p,x,174,6,color)
  // No real advertisement is copied.
  p.fillStyle='#c9d3cf';p.fillRect(404,8,356,176)
  p.fillStyle='#8fa99c';p.fillRect(404,118,356,66)
  for(let i=0;i<5;i++){p.fillStyle=i%2?'#e8e4d8':'#5f7f8d';p.fillRect(432+i*62,58+i%2*14,44,84)}
}
// The coloured lines are a pattern, not a copy of the operator's map.
export function network(p:Ctx){
  p.fillStyle='#f5f5f1';p.fillRect(0,0,512,384)
  p.fillStyle='#4b5056';p.fillRect(0,0,512,34)
  text(p,'광역전철 노선도',14,18,20,300,white,600,'left')
  p.fillStyle='#cfe3ee';p.fillRect(14,222,484,20)
  const routes:[string,number[]][]=[
    ['#0052a4',[60,60,150,120,240,150,262,230,190,300,110,360]],['#00a84d',[150,130,330,130,360,200,330,276,170,276,140,200,150,130]],
    ['#ef7c1c',[90,70,200,110,300,170,340,300,430,350]],['#00a5de',[420,56,300,110,266,200,250,360]],
    ['#996cac',[30,150,130,170,260,160,400,180,490,150]],['#cd7c2f',[60,100,170,90,280,90,420,110]],
    ['#747f00',[390,60,390,240,330,310,120,320,40,290]],['#e6186c',[450,130,420,240,440,340]],
    ['#bdb092',[30,214,150,258,300,262,400,290,480,310]],['#77c4a3',[20,120,200,190,320,190,494,90]]]
  p.lineWidth=4;p.lineJoin='round'
  for(const [color,q] of routes){
    p.strokeStyle=color;p.beginPath();p.moveTo(q[0],q[1])
    for(let i=2;i<q.length;i+=2)p.lineTo(q[i],q[i+1])
    p.stroke()
    for(let i=0;i<q.length-2;i+=2)for(let k=0;k<4;k++)
      circle(p,q[i]+(q[i+2]-q[i])*k/4,q[i+1]+(q[i+3]-q[i+1])*k/4,2.4,white)
  }
}

// Stickers on the fixed glass. The verse and the notice are our own.
/** White verse straight on the dark glass. Photos 30257 and 30197. */
export function verse(p:Ctx){
  text(p,'첫차를 기다리며',128,40,30,240,white)
  const lines=['아직 어두운 창에','내 얼굴이 먼저 도착한다','','먼 데서 바람이 불면','불빛이 뒤따라오고','','오늘도 나는','한 칸의 아침을 탄다']
  lines.forEach((line,i)=>line&&text(p,line,128,104+i*34,20,236,white,500))
}
/** Golden notice as high as the doors, and the lit box above it.
 * Photos 30243, 30218 and 32426. */
export function gateNotice(p:Ctx,w:number,h:number){
  const glow=p.createLinearGradient(0,0,0,h)
  glow.addColorStop(0,'#e9b83c');glow.addColorStop(.55,'#c9821b');glow.addColorStop(1,'#8d4f10')
  p.fillStyle=glow;p.fillRect(0,0,w,h)
  p.fillStyle='#ffe9a033'
  for(let i=0;i<14;i++){
    const t=i*Math.PI/7
    p.beginPath();p.moveTo(w*.27,h*.4)
    p.lineTo(w*.27+Math.cos(t)*w,h*.4+Math.sin(t)*w);p.lineTo(w*.27+Math.cos(t+.2)*w,h*.4+Math.sin(t+.2)*w);p.fill()
  }
  circle(p,w*.27,h*.4,w*.14,'#fff3c4')
  p.fillStyle='#6d3b0c'
  for(let i=0;i<9;i++)p.fillRect(w*(.03+i*.055),h*(.8-.05*(i*5%4)),w*.045,h*.2)
  p.fillStyle='#f6c945';p.fillRect(w*.53,0,w*.47,h)
  p.fillStyle='#8d4f10';p.fillRect(w*.525,0,w*.01,h)
  text(p,'강변의',w*.765,h*.24,h*.1,w*.4,'#4a2a0a',700)
  text(p,'아침',w*.765,h*.42,h*.17,w*.42,'#7d1f12',800)
  text(p,'걸어서 5분',w*.765,h*.62,h*.075,w*.4,'#4a2a0a',600)
  p.fillStyle='#fff6d8';p.fillRect(w*.58,h*.8,w*.37,h*.1)
  text(p,'한강공원 산책길',w*.765,h*.85,h*.05,w*.35,'#4a2a0a',600)
}
export function gateBox(p:Ctx,w:number,h:number){
  p.fillStyle='#fffbe9';p.fillRect(0,0,w,h)
  p.fillStyle='#e8b52e';p.fillRect(0,h*.84,w,h*.16)
  text(p,'강변의 아침을 걷다',w/2,h*.44,h*.5,w*.9,'#3a2a12',800)
}

/** Which side the expresses and the all-stop trains leave from. A slim strip
 * in the first phase (photos 26546, 26553), a tall band later (39124, 2955). */
function grade(p:Ctx,w:number,h:number,hand:-1|1,slim:boolean){
  const half=w/2,left=hand<0
  p.fillStyle=slim?'#ece9e4':'#a9aba8';p.fillRect(0,0,w,h)
  p.fillStyle='#c8202f';p.fillRect(left?0:half,0,half,h)
  for(const fast of [true,false]){
    const side=fast?hand:-hand as -1|1,color=fast?white:ink,angle=side>0?0:Math.PI
    const at=(u:number)=>half+side*u*half
    if(slim){
      text(p,fast?'급행':'일반',at(.2),h*.52,h*.62,half*.34,color,700)
      text(p,fast?'Express':'All Stop',at(.52),h*.32,h*.3,half*.28,color)
      text(p,fast?'急行':'一般',at(.52),h*.72,h*.26,half*.28,color)
      arrow(p,at(.8),h*.52,angle,h*.3,color)
    }else{
      arrow(p,at(.66),h*.25,angle,h*.14,color)
      text(p,fast?'급행':'일반',at(.52),h*.62,h*.24,half*.6,color,700)
      text(p,fast?'急行  Express':'All Stop  一般',at(.48),h*.84,h*.11,half*.72,color)
    }
  }
}

export function nineSigns(c:Course,st:Platform,stops:Stop[],links:Line[],make:Make){
  const s=st.stop,phase1=+s.code<=925,split=['905','907','920'].includes(s.code)
  const express=c.line.code==='K9X'&&fast(s)
  const sorted=stops.filter(stop=>+stop.code>=901&&+stop.code<=938)
  const rapid=sorted.filter(fast)
  const pair=(list:Stop[],dir:number):Pair=>{
    const i=list.findIndex(stop=>stop.code===s.code)
    return i<0?{}:{prev:list[i-dir],next:list[i+dir]}
  }
  const board=(id:string,dir:number,side:number,x:boolean)=>make(id,1024,512,p=>{
    const adjacent=pair(split&&x?rapid:sorted,dir)
    if(phase1)ceramic(p,s,adjacent,side)
    else illuminated(p,s,adjacent,side)
  })
  const strip=(id:string,dir:number,side:number,x:boolean)=>make(id,960,160,p=>
    lintel(p,s,pair(sorted,dir),pair(rapid,dir),side,split,x))
  const guide=(id:string,dir:number,x:boolean)=>{
    const list=x?rapid:sorted,last=list[dir>0?list.length-1:0]
    return make(id,1280,256,p=>platform(p,pair(list,dir),last,x),1.12)
  }
  const dir=c.dir,face=c.layoutSign(st.d)
  // Gimpo has an airport railway face across the island. Its Line 9
  // wall is on the left at B3 and the right at B4.
  const orientation=s.code==='902'?c.doorSide(st):split&&!express?-face:face
  const name=board('name',dir,orientation,express),opposite=board('reverse',-dir,orientation,express)
  const toward=c.doorSide(st)
  const header=strip('header',dir,toward,express),farHeader=strip('farHeader',-dir,toward,express)
  const active=guide('platform',dir,express),farPlatform=guide('farPlatform',-dir,express)
  const out=make('exit',1440,s.code==='907'?160:256,p=>exit(p,s,links),1.12)
  const pole=make('column',384,512,p=>{
    const col=phase1?ink:white
    p.fillStyle=phase1?'#ece9e4':'#373735';p.fillRect(0,0,384,512)
    if(phase1)text(p,s.code,192,92,64,201,col,500)
    else badge(p,192,99,77,s.code)
    text(p,s.name,192,251,96,337,col)
    text(p,s.en,192,349,42,343,col,500)
    text(p,reading(s),192,411,29,344,col,500)
  })
  const ends=(dir:number)=>sorted[dir>0?sorted.length-1:0]
  const late:Partial<Record<'nineScreen'|'nineFarScreen',string>>=phase1?{}:{
    nineScreen:make('screen',768,192,p=>screens(p,ends(dir)),1.25),
    nineFarScreen:make('farScreen',768,192,p=>screens(p,ends(-dir)),1.25)}
  const graded:GradeSigns={}
  if(['920','925','938'].includes(s.code)){
    const [w,h]=phase1?[1088,128]:[1024,512]
    graded.nineGradeLeft=make('gradeLeft',w,h,p=>grade(p,w,h,-1,phase1))
    graded.nineGradeRight=make('gradeRight',w,h,p=>grade(p,w,h,1,phase1))
  }
  const base={...late,...graded,name,opposite,header,farHeader,platform:active,farPlatform,exit:out,pole}
  if(!split)return base as typeof base & IslandSigns
  const other=board('other',dir,-orientation,!express),farOther=board('farOther',-dir,-orientation,!express)
  const otherHeader=strip('otherHeader',dir,-toward,!express)
  const farOtherHeader=strip('farOtherHeader',-dir,-toward,!express)
  const otherPlatform=guide('otherPlatform',dir,!express),farOtherPlatform=guide('farOtherPlatform',-dir,!express)
  const band=(x:boolean)=>make(x?'expressBand':'localBand',500,100,p=>{
    p.fillStyle=x?'#bf1e2b':'#444746';p.fillRect(0,0,500,100)
    text(p,x?'급행':'일반',98,51,74,165)
    text(p,x?'Express':'Local',291,32,35,171)
    text(p,x?'急行':'普通',291,73,30,163)
  })
  return {...base,
    nineLocalName:express?other:name,nineExpressName:express?name:other,
    nineFarLocalName:express?farOther:opposite,nineFarExpressName:express?opposite:farOther,
    nineLocalHeader:express?otherHeader:header,nineExpressHeader:express?header:otherHeader,
    nineFarLocalHeader:express?farOtherHeader:farHeader,nineFarExpressHeader:express?farHeader:farOtherHeader,
    nineLocalPlatform:express?otherPlatform:active,nineExpressPlatform:express?active:otherPlatform,
    nineFarLocalPlatform:express?farOtherPlatform:farPlatform,nineFarExpressPlatform:express?farPlatform:farOtherPlatform,
    nineLocalBand:band(false),nineExpressBand:band(true)}
}
