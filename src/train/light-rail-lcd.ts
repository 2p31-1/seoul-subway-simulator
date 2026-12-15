import {readings} from '../scene/signReadings.ts'
import {seoulLabel} from '../seoul/stock.ts'
import {type Ctx,campaign,dot,ink,label,localTime,path,rect,transferBadge,white,yellow} from './passenger-art.ts'
import type {StopLabel} from './printing.ts'

type Feed={
  stops:readonly StopLabel[],lineStops:readonly StopLabel[],i:number,next:string,destination:string,side:number,
  arriving:boolean,page:number,ad:number,now?:number,speed:number,remaining:number,vehicle:string
}
const red='#ff3039',gold='#bd9535'
const destinationName=(f:Feed)=>f.stops.find(s=>s.name===f.destination)?.en||f.destination

// Tap-seok (vAx_dks79_Y) has one red line. EverLine has two,
// left aligned, as on the approach to Dongbaek (y2zzqXJeXcI).
function led(p:Ctx,f:Feed,ever:boolean){
  const english=f.page%2===1,stop=f.stops[f.i],name=english?stop?.en||f.next:f.next
  rect(p,0,0,1280,360,'#131417')
  if(ever){
    const header=english?(f.arriving?'This station is':'Next station is'):(f.arriving?'이번 역은':'다음 역은')
    const message=english?name:name+'역 입니다'
    for(const [k,s] of [header,message].entries()){
      const width=Math.min(1180,s.length*(english?65:119))
      label(p,s,42+width/2,99+k*165,139,red,width,600)
    }
  }else{
    const terminal=f.arriving&&f.i===f.stops.length-1&&f.page>=2
    const header=english?(f.arriving?'This station is ':'Next station is '):(f.arriving?'이번역 : ':'다음역 : ')
    label(p,terminal?(english?'Terminus station':'종착역입니다'):header+name,640,184,242,red,1210,600)
  }
  // LED texture is compressed vertically onto the narrow end sign.
  const pitch=ever?10:16
  for(let y=0;y<360;y+=pitch)rect(p,0,y,1280,2,'#1e1414aa')
  for(let x=0;x<1280;x+=9)rect(p,x,0,2,360,'#1e1414aa')
}

// Two independently fed screens. The orange/blue Incheon 2 passenger
// screen changes to ads without interrupting the route map (DhWIPOGDvlM).
function incheon(p:Ctx,f:Feed){
  const stop=f.stops[f.i],blue='#153681'
  rect(p,0,0,1280,360,'#f4f3ee')
  rect(p,0,0,640,64,'#ee7d32')
  label(p,f.destination,157,33,42,blue,275)
  rect(p,0,64,640,235,blue)
  if(f.page===2&&!f.arriving){
    label(p,'This train is bound for',320,147,43,white,553,500)
    label(p,destinationName(f),320,216,68,white,577,500)
  }else if(f.page===3&&!f.arriving)campaign(p,f.ad)
  else{
    label(p,f.arriving?'이번역':'다음역',111,132,45,white,177)
    label(p,f.arriving?'This stop':'Next stop',111,178,29,white,180,500)
    rect(p,212,91,2,176,'#b0c7e3')
    label(p,f.next,424,137,67,white,373)
    label(p,stop?.en||'',424,201,32,white,375,500)
    label(p,readings[f.next]||'',424,250,22,white,358,500)
    if(f.side)label(p,f.side<0?'내리실 문은 왼쪽입니다':'내리실 문은 오른쪽입니다',316,331,33,ink,555)
  }
  p.save();p.translate(640,0)
  label(p,f.destination,136,31,34,blue,226)
  label(p,'For '+destinationName(f),378,32,21,blue,224)
  rect(p,20,55,600,2,blue)
  const order=[...f.lineStops].sort((a,b)=>a.code.localeCompare(b.code))
  const count=Math.ceil(order.length/2),dx=506/Math.max(1,count-1)
  rect(p,57,121,525,8,'#138375');rect(p,57,261,525,8,'#138375');rect(p,56,121,8,148,'#138375')
  order.forEach((s,k)=>{
    const upper=k<count,x=76+dx*(upper?count-1-k:k-count),y=upper?125:265
    const active=s.code===stop?.code
    dot(p,x,y,active?9:6,active?'#ef6c37':blue)
    p.save();p.translate(x,upper?y-4:y+4);p.rotate(upper?-.76:.76)
    label(p,s.name,34,0,active?16:13,active?ink:blue,61)
    p.restore()
  })
  label(p,f.next,320,187,31,ink,315)
  label(p,stop?.en||'',320,219,21,ink,310)
  if(f.now!==undefined)label(p,localTime(f.now),75,340,19,ink,115)
  p.restore()
}

// Ui-Sinseol, Sungshin Women's University (UCJWUhuBpvs). Door LCD plus
// an independent media screen with live train speed above the gangway.
function ui(p:Ctx,f:Feed){
  const violet='#555384',lime='#a4bb46',english=f.page%2===1
  const stop=f.stops[f.i],links=stop?.transfers??[]
  rect(p,0,0,640,360,'#faf9fe')
  rect(p,0,0,640,51,violet);rect(p,0,304,640,56,violet)
  label(p,f.destination+' 행',136,28,31,'#d6ee94',236)
  if(f.vehicle)label(p,'편성번호  '+f.vehicle,511,28,25,white,226)
  dot(p,320,8,74,lime);dot(p,320,8,65,violet)
  label(p,'Ui',320,28,55,white,76,800)
  links.forEach((id,k)=>transferBadge(p,id,167+k*46,106,20))
  if(links.length)label(p,english?'Transfer':'환승',345,107,24,violet,126)
  rect(p,0,192,640,15,lime);rect(p,39,127,562,148,lime,73)
  rect(p,47,135,546,132,white,66)
  label(p,english?stop?.en||f.next:f.next,320,204,english?54:64,ink,498)
  if(f.side){
    const words=english?'THE DOORS ARE ON YOUR '+(f.side<0?'LEFT':'RIGHT'):'내리실문은  '+(f.side<0?'왼쪽':'오른쪽')+'  입니다'
    label(p,words,320,333,english?29:36,white,598)
  }
  p.save();p.translate(640,0)
  rect(p,0,0,640,360,violet)
  p.save();p.translate(138,0);campaign(p,f.ad,502,284);p.restore()
  label(p,String(Math.round(f.speed)),69,110,51,white,125)
  label(p,'km/h',69,162,25,white,108)
  if(f.now!==undefined)label(p,localTime(f.now,true),142,322,32,white,236)
  label(p,'우이신설선',489,322,32,white,233)
  p.restore()
}

// Gimpo Goldline, Gochon (rLe0y2uWt9E). The destination, number and
// current stop stay in the header throughout the door animation.
function gimpo(p:Ctx,f:Feed){
  const stop=f.stops[f.i]
  rect(p,0,0,640,360,'#f6f7fa')
  label(p,f.arriving?'이번역':'다음역',67,42,29,ink,117)
  label(p,f.arriving?'This station':'Next station',67,72,17,ink,121)
  label(p,f.next,221,43,41,ink,166);label(p,stop?.en||'',221,80,17,ink,172)
  dot(p,363,55,47,gold);dot(p,363,55,33,white)
  label(p,stop?.code.replace(/^G/,'')||'',363,55,24,ink,62)
  label(p,'종착역',526,19,17,ink,118)
  label(p,f.destination,526,53,34,ink,188);label(p,destinationName(f),526,84,15,ink,187)
  rect(p,0,104,640,5,'#18276c')
  if(f.arriving&&f.side&&f.page%4!==0){
    label(p,'출입문 정보',147,146,25,ink,220)
    label(p,'Door Information',147,174,17,ink,230,500)
    const closed=f.page===1
    for(const d of [-1,1]){
      const x=145+d*(31+(closed?0:34))
      rect(p,x-30,192,60,121,gold,4)
      rect(p,x-20,205,40,54,white,5)
      if(closed)continue
      path(p,'#e74325',x,265,x+d*34,265,x+d*34,257,x+d*48,272,x+d*34,287,x+d*34,279,x,279)
    }
    label(p,f.side<0?'왼쪽':'오른쪽',145,336,23,ink,138)
    p.save();p.translate(280,126);campaign(p,f.ad,344,215);p.restore()
  }else{
    const order=[...f.lineStops].sort((a,b)=>a.code.localeCompare(b.code))
    rect(p,58,165,524,110,gold,44);rect(p,65,172,510,96,white,37)
    order.forEach((s,k)=>{
      const x=73+121*(k<5?k:9-k),y=k<5?170:271
      dot(p,x,y,18,s.code===stop?.code?'#009267':gold);dot(p,x,y,12,white)
      label(p,s.code.replace(/^G/,''),x,y,11,ink,23)
      label(p,s.name,x,y+34,19,ink,114)
      label(p,s.en,x,y+54,13,ink,112,500)
    })
  }
}

// Sillim station (EZWxgZA7sMQ) and the single amber gangway LED,
// 2427junction.com/61a-8sl13.jpg.
function sillim(p:Ctx,f:Feed){
  const stop=f.stops[f.i],english=f.page%2===1,links=stop?.transfers??[]
  const blue='#183362',dark='#090e17',amber='#ff9c28'
  const bg=p.createLinearGradient(0,0,0,360)
  bg.addColorStop(0,blue);bg.addColorStop(1,dark)
  p.fillStyle=bg;p.fillRect(0,0,640,360)
  rect(p,0,0,640,62,'#f5f4ea')
  label(p,'신림선',70,32,24,blue,111)
  const destination=f.destination==='관악산'?'관악산(서울대)':f.destination
  label(p,english?'Bound for '+destinationName(f):destination+' 행',314,33,32,blue,361)
  if(f.now!==undefined)label(p,localTime(f.now),562,33,28,blue,114)
  if(links.length&&f.page>=2){
    const link=seoulLabel(links[(f.page-2)%links.length])
    label(p,'환승    '+link.name,320,149,48,yellow,575)
    label(p,'Transfer for    '+link.en,320,227,35,white,576)
    rect(p,0,284,640,76,dark)
    label(p,f.next,320,325,28,white,600)
  }else{
    label(p,english?'STATION':f.arriving?'이번 역':'다음 역',99,159,31,white,162)
    label(p,english?stop?.en||f.next:f.next,339,159,45,yellow,263)
    if(f.side){
      label(p,english?'DOOR':'내리실문',99,264,30,white,162)
      label(p,english?(f.side<0?'LEFT':'RIGHT'):f.side<0?'왼쪽':'오른쪽',339,264,43,'#ade9d4',213)
    }
    rect(p,488,62,7,298,'#7196c2')
    const start=Math.max(0,Math.min(f.i-1,f.stops.length-3))
    f.stops.slice(start,start+3).forEach((s,k)=>{
      const y=302-k*91,active=start+k===f.i
      dot(p,491,y,active?10:6,active?yellow:white)
      label(p,english?s.en:s.name,566,y,20,active?yellow:white,124)
    })
  }
  rect(p,640,0,640,360,dark)
  label(p,english?stop?.en||f.next:f.next,960,182,202,amber,468,600)
  if(f.side)label(p,f.side<0?'◀':'▶',f.side<0?689:1231,182,182,amber,72)
}

// Maglev (31zixzD6F_w, NvaynRUl_OM, n3-y9DXYzHM). Bottom miniature
// uses the distance to the active stop, including on the return trip.
function maglev(p:Ctx,f:Feed){
  const current=f.stops[f.i],previous=f.stops[f.i-1]
  const distance=Math.abs((current?.d??0)-(previous?.d??0))
  const progress=distance&&Number.isFinite(f.remaining)?Math.max(0,Math.min(1,1-f.remaining/distance)):
    f.arriving?1:0
  rect(p,0,0,640,360,'#101415')
  label(p,f.destination+'행',166,26,26,yellow,282)
  label(p,Math.round(f.speed)+' km/h',530,26,27,yellow,182)
  p.save();p.translate(47,53);campaign(p,f.ad,546,221);p.restore()
  if(f.arriving&&f.side){
    const x=f.side<0?42:598
    path(p,'#38dc4e',x,110,x+39*f.side,164,x,218)
  }
  if(previous){
    rect(p,99,301,442,3,white)
    label(p,previous.name,100,333,21,white,197)
    dot(p,99,303,7,white)
  }
  const x=previous?99+progress*442:541
  label(p,f.next,540,333,21,white,193)
  dot(p,541,303,7,white)
  rect(p,x-39,280,78,22,'#f9cc51',11)
  rect(p,x-35,283,70,13,'#213875',6)
  for(let k=-2;k<=2;k++)rect(p,x+k*11-3,286,7,7,'#b6d6e9')
}

export function lightRail(p:Ctx,line:string,f:Feed){
  rect(p,0,0,1280,360,'#101415')
  switch(line){
    case 'Kb':return incheon(p,f)
    case 'Kj':case 'Kk':return led(p,f,line==='Kk')
    case 'Kl':return ui(p,f)
    case 'Km':return gimpo(p,f)
    case 'Kn':return sillim(p,f)
    case 'Kp':return maglev(p,f)
  }
}
