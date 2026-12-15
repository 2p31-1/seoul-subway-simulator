import type {Course,Platform} from '../course.ts'
import type {Stop} from '../lines.ts'
import {campaign,rect} from '../train/lcd.ts'
import {seatTier,seatDensity} from '../train/seated-load.ts'
import {saloonProfile} from '../train/saloon-profile.ts'
import {stationFont} from './koreanSigns.ts'

type Ctx=CanvasRenderingContext2D
const white='#f5f7ff',yellow='#ffeb58',dark='#080b13',blue='#147ac6'
const lime='#c5ef52',orange='#ff992e',red='#ff4d32'
export type BoardDisplay={
  page:number,dest:string,status:string,marker?:number,now?:string,type?:string,express?:boolean,
  second?:string,due?:string,minutes?:number,nextMinutes?:number,arriving?:boolean,here?:boolean,previous?:boolean,
  next?:Stop,number?:string,otherTrain?:{where:string,due:number,express?:boolean},
  following?:{stop:Stop,dwell:boolean,marker:number},date?:Date,
  first?:{name:string,time:string},last?:{name:string,time:string}
}

// Platform equipment belongs to the station, independent of the train's
// operator. A site-specific exception wins over a corridor-level reference.
export function boardStyle(line:string,station:string,korail:boolean){
  if(korail){
    if(line==='Kd'&&station==='K222')return 'bokjeong'
    if(line.startsWith('Kc'))return 'gyeongui'
    return 'rail'
  }
  if(line.startsWith('K1'))return 'cityHall'
  if(/^K[2-4]/.test(line))return 'metro'
  if(/^K[5-8]/.test(line))return 'smrt'
  if(line.startsWith('K9'))return 'nine'
  if(line==='Ke')return 'arex'
  if(line==='Ka')return 'incheon'
  return 'regional'
}
// A single 16:9 monitor, without a second panel for advertising.
// Hanam Pungsan (8TEJ7PzVwC8), Samsan Gymnasium (mg9111g59R4) and
// the Bundang platform of Bokjeong (8qo5o6WC-P8).
export function singleBoard(line:string,station:string){
  return line==='K5'&&station==='556'||line==='K7'&&station==='757'||line==='Kd'&&station==='K222'
}
function text(p:Ctx,s:string,x:number,y:number,size:number,color:string,width:number,rail=false,weight=700){
  p.font=weight+' '+size+'px '+stationFont(rail,s)
  p.textAlign='center';p.textBaseline='middle';p.fillStyle=color
  p.fillText(s,x,y,width)
}
// Avoid squeezing long English names such as Seoul Nat'l Univ. of Education
// onto one line in the train strip and the second-arrival column.
function label(p:Ctx,s:string,x:number,y:number,size:number,color:string,width:number){
  const mid=s.length/2
  let split=0
  if(s.length*size>width*2.5){
    for(let i=1;i<s.length-1;i++){
      if(s[i]===' '&&Math.abs(i-mid)<Math.abs(split-mid))split=i
    }
  }
  if(!split)return text(p,s,x,y,size,color,width)
  const height=Math.round(size*.78)
  text(p,s.slice(0,split),x,y-height*.54,height,color,width)
  text(p,s.slice(split+1),x,y+height*.54,height,color,width)
}
function calendar(d:Date){
  const pad=(n:number)=>String(n).padStart(2,'0')
  return d.getUTCFullYear()+'년 '+pad(d.getUTCMonth()+1)+'월 '+pad(d.getUTCDate())+'일('+
    '일월화수목금토'[d.getUTCDay()]+'요일)'
}

// Dot pitch stays fixed in the 1280×360 source texture. Leave a dark
// substrate visible when the mip levels merge the lamps into a single line.
function matrix(p:Ctx){
  p.fillStyle='#0e0b0a7a'
  for(let i=0;i<1280;i+=6)p.fillRect(i,0,1.6,360)
  for(let j=0;j<360;j+=6)p.fillRect(0,j,1280,1.6)
}

export class PlatformScreen{
  readonly style:ReturnType<typeof boardStyle>
  private course:Course
  private st:Platform
  private stops:Stop[]
  constructor(course:Course,st:Platform,korail:boolean){
    this.course=course
    this.st=st
    this.stops=course.stations.map(s=>s.stop)
    this.style=boardStyle(course.line.code,st.stop.code,korail)
  }
  private station(index:number){
    if(index<0&&this.course.line.code==='K2')index+=this.stops.length-1
    return this.stops[index]
  }
  // Train positions advance in travel order. The rightmost dot always
  // denotes the platform where the display is mounted, including on a loop.
  private location(p:Ctx,d:BoardDisplay){
    const {st,stops,style}=this,en=d.page%2===1
    const count=this.course.line.code==='K2'?Math.min(4,stops.length-1):Math.min(4,st.index+1)
    // Leave room for full-width labels at both ends and the centre bezel
    // on the left-hand side of the Incheon information screen.
    const step=count===1?0:484/(count-1),start=st.index-count+1
    const at=(i:number)=>562-(st.index-i)*step
    const rail=style==='bokjeong',bar=this.course.line.color
    rect(p,8,291,624,14,bar)
    for(let i=start;i<=st.index;i++){
      const x=at(i),s=this.station(i),here=i===st.index
      const color=here?yellow:white
      if(i>start)text(p,'› › ›',x-step*.5,297,19,white,61)
      rect(p,x-11,287,22,22,color,11)
      rect(p,x-6,292,12,12,dark,6)
      if(rail)rect(p,x-60,313,120,35,'#f9f9f9',17)
      if(en&&!rail)label(p,s.en,x,332,21,color,126)
      else text(p,en?s.en:s.name,x,332,en?21:26,rail?dark:color,rail?111:126,rail)
    }
    const train=(marker:number|undefined)=>{
      if(marker===undefined||marker<start||marker>st.index)return
      const x=at(marker)
      rect(p,x-24,251,48,35,white,8)
      rect(p,x-20,255,40,17,'#30435f',4)
      rect(p,x-15,276,7,5,'#ed402f',2)
      rect(p,x+8,276,7,5,'#ed402f',2)
      rect(p,x-22,269,44,4,bar)
    }
    train(d.following?.marker)
    train(d.marker)
  }
  // Noryangjin (v0KckTcCLvc) has three rows and a red class indicator.
  // The Gyeongui display at Daegok (JwcSvj4leN8) has two and a car count.
  private korail(p:Ctx,d:BoardDisplay){
    const en=d.page%2===1,two=this.style==='gyeongui'
    const {dest,status,type,express,next}=d,n=this.course.line.train?.count
    const destination=en?dest.replace(/^For /,''):express?dest.replace(/행$/,''):dest
    const detail=two&&n&&!express?(en?n+' cars':n+'량'):express?type:''
    rect(p,0,0,1280,360,'#1d1b19')
    const y=two?97:67
    text(p,en?'This train':'이번열차',271,y,two?98:91,lime,455,true)
    text(p,':',524,y,94,lime,56,true)
    text(p,destination,detail?777:899,y,two?104:99,orange,detail?396:656,true)
    if(detail)text(p,detail,1114,y,90,express?red:orange,217,true)
    if(two){
      text(p,d.arriving&&!en?'열차가 잠시후 도착합니다':status,640,257,101,d.arriving?orange:lime,1188,true)
    }else if(next&&d.here){
      text(p,en?'Next stop':'다음에 정차하는 역은',640,181,92,lime,1170,true)
      text(p,en?next.en:next.name+' 역입니다',640,295,90,orange,1150,true)
    }else{
      text(p,status,640,181,91,d.arriving?red:orange,1196,true)
      text(p,en?'Stand behind the line':'안전선 안쪽에 서 주십시오',640,293,82,lime,1170,true)
    }
    matrix(p)
  }
  // Three physical labels below the lamps at Dangsan (4KSvxBgVurQ).
  // The two-service page follows Gimpo Airport (HjhOA91p3OI).
  private nine(p:Ctx,d:BoardDisplay){
    const {st}=this,en=d.page%2===1
    const type=en&&!d.express?'All Stop':d.type??''
    const n=this.course.line.train?.count
    const cars=n?en?n+' cars':n+'량':''
    const number=d.number&&/\d/.test(d.number)?' ('+d.number+')':''
    rect(p,0,0,1280,360,'#151510')
    if(d.otherTrain&&!d.arriving&&!d.here){
      const type2=d.otherTrain.express?(en?'Express':'급행'):(en?'All Stop':'일반')
      const service=(y:number,label:string,kind:string,destination:string,ink:string)=>{
        text(p,label,347,y,48,ink,473)
        text(p,kind,928,y,48,ink,444)
        text(p,destination.replace(/^For /,''),640,y+63,67,lime,1160)
      }
      service(36,en?'This train':'이번열차',type,d.dest,d.express?red:orange)
      service(171,en?'Next train':'다음열차',type2,d.otherTrain.where,d.otherTrain.express?red:orange)
    }else{
      text(p,en?'This train':d.arriving?'지금':'이번열차',246,53,77,lime,440)
      text(p,d.dest,812,53,83,orange,688)
      text(p,cars+' '+type+(en?'':'열차')+number,640,145,79,d.express?red:lime,1160)
      text(p,d.status,640,232,75,orange,1150)
    }
    if(d.marker!==undefined&&d.marker>=st.index-2&&d.marker<=st.index){
      const x=1090+(d.marker-st.index)*450
      rect(p,x-52,276,104,19,d.express?red:lime,8)
    }
    matrix(p)
    rect(p,0,300,1280,60,'#191a1d')
    for(let i=-2;i<=0;i++){
      const stop=this.station(st.index+i)
      if(stop)text(p,en?stop.en:stop.name,1090+i*450,333,40,white,347)
    }
  }
  // City Hall (HLrVqSnOB0o) and Sinseol-dong (0apTCWFVgrY).
  private cityHall(p:Ctx,d:BoardDisplay){
    const {st}=this,en=d.page%2===1,next=this.station(st.index+1)
    rect(p,0,0,640,57,'#f3f5fb')
    rect(p,148,-24,322,81,this.course.line.color,40)
    text(p,'서울교통공사',76,28,19,'#144785',128)
    text(p,st.stop.name,308,18,22,white,248)
    text(p,st.stop.en,308,42,17,white,245)
    if(next)text(p,en?'To '+next.en:next.name+' 방면',554,28,21,'#143857',135)
    if(d.type){
      rect(p,66,79,91,43,d.express?'#d43435':'#12accf',21)
      text(p,d.type,111,102,26,white,81)
    }
    const subject=!en&&(d.arriving||d.status==='전역 출발')
    text(p,d.dest,321,102,48,yellow,295)
    if(subject)text(p,'열차가',540,102,41,white,136)
    const state=en?d.status:d.arriving?'곧 도착합니다.':
      d.status==='전역 출발'?'전역을 출발하였습니다.':d.status
    text(p,state,316,d.otherTrain?163:185,46,white,578)
    const other=d.otherTrain
    if(other){
      rect(p,51,203,76,34,other.express?'#d43435':'#12accf',17)
      text(p,other.express?(en?'Exp.':'급행'):(en?'Local':'일반'),89,221,21,white,71)
      text(p,other.where,231,221,31,yellow,192)
      text(p,en?other.due+' min':other.due+'분 후 도착 예정',461,221,29,white,249)
    }
  }
  // The 2025 platform sequence at Sadang (JyC70rPgBvA, 0:38–2:08)
  // alternates a paired list and a large location alert.
  private metro(p:Ctx,d:BoardDisplay){
    const {st}=this,en=d.page%2===1,line=this.course.line
    const {dest,second,status,now='',due='',type,express}=d
    rect(p,25,14,38,34,'#1552b3',17)
    text(p,'서울교통공사',122,32,17,white,108)
    text(p,now,320,32,32,white,135)
    if(d.date)text(p,calendar(d.date),511,32,16,white,207)
    else text(p,st.stop.code+' '+(en?st.stop.en:st.stop.name),516,32,19,white,195)
    const badge=express
    const y=second?105:111
    if(type&&badge){
      rect(p,28,y-23,94,46,'#d43435',21)
      text(p,type,75,y+1,27,white,85)
    }
    // Seoul Metro's February 2026 photo of Dongdaemun History & Culture
    // Park shows two train locations and a two-line loop direction label.
    const direction=(value:string,x:number,y:number,w:number,size:number)=>{
      if(!en&&line.code==='K2'&&value.endsWith(' 방면')){
        text(p,value.slice(0,-3)+'역',x,y-16,34,yellow,w)
        text(p,'방향',x,y+19,29,yellow,w)
      }else if(en)label(p,value,x,y,size,yellow,w)
      else text(p,value,x,y,size,yellow,w)
    }
    if(second){
      direction(dest,badge?220:148,y,badge?178:266,43)
      text(p,status,464,y,39,white,285)
      direction(second,148,200,256,39)
      if(d.following){
        const {stop,dwell}=d.following
        label(p,en?stop.en:stop.name+'역',388,200,39,white,191)
        text(p,en?(dwell?'Arrived':'Left'):(dwell?'도착':'출발'),554,200,36,white,123)
      }else{
        text(p,due,359,200,39,white,126)
        text(p,en?'Scheduled':'도착 예정',522,200,34,white,169)
      }
    }else{
      const heading=!en&&line.code==='K2'?dest.replace(/ 방면$/,'역 방향'):dest
      const state=en?status:d.arriving?'열차 접근 중':d.here?'당역 도착':status
      text(p,heading,badge?367:316,y,57,yellow,badge?451:579)
      text(p,state,316,194,53,white,584)
    }
  }
  // Hanam Pungsan (8TEJ7PzVwC8) and Samsan Gymnasium
  // (mg9111g59R4, 0:04, 0:19, 0:46, 0:53). The Bucheon/Incheon section
  // retains the same screen family with a different operating logo.
  private smrt(p:Ctx,d:BoardDisplay){
    const en=d.page%2===1,firstLast=d.first&&d.last&&d.page===2&&!d.here&&!d.arriving
    const ict=this.course.line.code==='K7'&&+this.st.stop.code>=751
    const glow=p.createLinearGradient(0,0,0,226)
    glow.addColorStop(0,'#064a9f');glow.addColorStop(.6,'#03132c');glow.addColorStop(1,'#05080c')
    p.fillStyle=glow;p.fillRect(0,0,640,226)
    text(p,ict?'인천교통공사':'서울교통공사',98,30,19,white,162)
    text(p,d.now??'',558,30,30,white,118)
    if(firstLast){
      text(p,'우리역 첫차, 막차',320,30,23,white,252)
      for(const [i,row] of [d.first!,d.last!].entries()){
        const y=105+i*91
        text(p,i?'막차':'첫차',94,y,37,yellow,147)
        text(p,row.name,293,y,46,white,235)
        text(p,row.time,518,y,51,'#32abff',175)
      }
      return
    }
    if(d.previous&&d.page===6){
      text(p,d.dest,237,100,52,yellow,294)
      text(p,'열차가',474,100,43,white,157)
      text(p,'전역을 출발하였습니다',320,194,46,white,557)
      return
    }
    const clock=d.minutes&&d.page===4
    if(clock){
      text(p,'이번열차',117,102,33,white,165)
      text(p,d.dest,399,102,50,yellow,364)
      text(p,'지금시각',159,194,38,white,209)
      text(p,d.now??'',426,194,58,'#32abff',307)
      return
    }
    const eta=(minutes:number,x:number,y:number,ink:string)=>{
      text(p,String(minutes),x,y,65,ink,89)
      text(p,en?'min':'분후',x+80,y-14,21,white,82)
      text(p,en?'until arrival':'도착예정',x+80,y+12,20,white,89)
    }
    text(p,en?'This train':'이번열차',102,102,33,white,161)
    label(p,d.dest,d.minutes?298:394,102,50,yellow,d.minutes?207:382)
    if(d.minutes)eta(d.minutes,473,102,'#29b3ef')
    if(d.second&&d.nextMinutes&&!d.here){
      text(p,en?'Next train':'다음열차',102,194,33,white,161)
      label(p,d.second,302,194,44,white,226)
      eta(d.nextMinutes,473,194,white)
    }else text(p,d.status,316,194,47,white,575)
  }
  // At Digital Media City (IpFz8itDdLM) the opposing directions share
  // the right display, separated by the clock. Do not invent other services.
  private airport(p:Ctx,d:BoardDisplay){
    const en=d.page%2===1,out=this.course.dir===1
    const row=this.stops,now=d.now??''
    rect(p,0,0,640,360,'#050607')
    rect(p,0,0,640,68,'#eafbff')
    rect(p,261,0,118,222,'#0055ab')
    text(p,'AREX',320,32,28,white,102)
    text(p,now,320,140,35,white,106)
    for(const side of [-1,1]){
      const x=320+side*186,ours=out===(side===1)
      const end=ours?row.at(-1)!:row[0]
      text(p,en?'To '+end.en:end.name+' 방면',x,34,33,'#034978',229)
      if(ours){
        text(p,d.dest,x,112,36,'#75e870',228)
        text(p,d.status,x,174,30,d.arriving?yellow:white,227)
      }else if(d.otherTrain){
        text(p,d.otherTrain.where,x,112,34,'#75e870',231)
        const eta=d.otherTrain.due
        text(p,eta===0?(en?'Now boarding':'정차 중'):en?eta+' min':eta+'분 후 도착예정',x,174,30,white,226)
      }else text(p,'—',x,143,36,'#b6c2c7',218)
    }
    rect(p,0,222,640,138,white)
    rect(p,0,267,640,10,'#009ad5')
    for(let i=-2;i<=2;i++){
      const x=320+122*i,s=row[this.st.index+(out?i:-i)]
      if(!s)continue
      rect(p,x-14,258,28,28,'#0866ac',14)
      if(i){
        rect(p,x-7,265,14,14,white,7)
        text(p,en?s.en:s.name,x,319,22,dark,112)
      }else{
        rect(p,263,232,114,112,'#0055ab',55)
        text(p,s.name,x,279,22,white,98)
        text(p,s.en,x,303,16,white,98)
      }
    }
  }
  // Gyesan (bzDLLeqS6kA): paired screens, clock column inside the
  // information display, current train in yellow and red minutes below.
  private incheon(p:Ctx,d:BoardDisplay){
    const en=d.page%2===1
    rect(p,0,0,640,360,'#12141e')
    rect(p,149,14,2,220,'#a8b0bd')
    rect(p,154,142,469,2,'#a8b0bd')
    text(p,'인천교통공사',80,46,18,white,119)
    if(d.date){
      text(p,(d.date.getUTCMonth()+1)+'월 '+d.date.getUTCDate()+'일',80,111,23,white,117)
      text(p,'일월화수목금토'[d.date.getUTCDay()]+'요일',80,144,24,white,117)
    }
    text(p,d.now??'',80,199,38,white,117)
    text(p,en?'This train':'이번열차',251,38,24,white,156)
    text(p,d.dest,386,97,44,yellow,427)
    if(d.minutes){
      text(p,en?'Arriving':'도착 예정',273,195,34,white,195)
      text(p,String(d.minutes),455,195,67,'#ff5575',99)
      text(p,en?'min':'분 후',560,195,31,white,104)
    }else text(p,d.status,386,195,37,white,430)
  }
  // Bokjeong (8qo5o6WC-P8) uses a separate destination, subject
  // and departure line above the white station labels.
  private bokjeong(p:Ctx,d:BoardDisplay){
    const en=d.page%2===1,green='#93fdaf'
    text(p,'KORAIL',92,24,26,'#3ac7ee',151,true)
    text(p,en?'This train':'이번열차',132,77,42,green,201,true)
    text(p,':',266,77,42,green,40,true)
    text(p,d.dest,444,77,46,white,283,true)
    if(!en&&d.previous){
      text(p,d.dest,226,142,46,white,277,true)
      text(p,'열차가',453,142,43,green,161,true)
      text(p,'전 역을',130,207,46,orange,201,true)
      text(p,'출발하였습니다',421,207,47,green,344,true)
    }else{
      text(p,d.status,318,174,51,green,570,true)
    }
  }
  private regional(p:Ctx,d:BoardDisplay){
    const {st}=this,en=d.page%2===1
    rect(p,0,0,640,62,this.course.line.color)
    text(p,st.stop.code,73,35,32,white,107)
    text(p,en?st.stop.en:st.stop.name,312,34,39,white,332)
    text(p,d.now??'',546,34,32,white,130)
    if(d.type){
      rect(p,40,89,104,54,d.express?'#d43435':blue,22)
      text(p,d.type,92,117,31,white,94)
    }
    text(p,d.dest,375,117,58,yellow,436)
    text(p,d.status,318,198,49,white,570)
  }
  // Line 1, Sinseol-dong (0apTCWFVgrY). The 10 → 1 panel uses the
  // game's occupied-seat model, shared with the passengers and Line 9.
  // There is no source of crowding data for a following train.
  private load(p:Ctx,d:BoardDisplay){
    const train=this.course.line.train
    const plan=train?.doors?.length&&saloonProfile(train)
    if(!plan||!d.now)return false
    const en=d.page%2===1,step=562/train.count
    const [hour,minute]=d.now.split(':').map(Number)
    const stop=this.st.stop
    const density=seatDensity(hour+(minute||0)/60,stop.name,stop.transfers?.length)
    const banks=2*(train.doors.length-1)
    if(!banks)return false
    rect(p,0,0,640,308,'#06080d')
    p.save()
    if(this.st.stop.code==='126'){
      const glow=p.createLinearGradient(0,0,0,308)
      glow.addColorStop(0,'#1088ee');glow.addColorStop(1,'#04103b')
      p.fillStyle=glow;p.fillRect(10,0,92,308)
      if(d.date)text(p,(d.date.getUTCMonth()+1)+'.'+d.date.getUTCDate(),56,23,19,white,80)
      text(p,d.now,56,56,27,white,84)
      text(p,'1호선',56,126,21,white,79)
      text(p,this.st.stop.name,56,165,23,white,79)
      text(p,this.st.stop.en,56,188,16,white,79)
      text(p,'서울교통공사',56,282,15,white,79)
      p.translate(102,0);p.scale(538/640,1)
    }
    text(p,en?'This train':'이번 열차',113,61,33,white,159)
    text(p,d.dest,304,61,36,yellow,205)
    text(p,en?'Occupancy':'혼잡도',511,61,33,white,184)
    for(let k=0;k<train.count;k++){
      const car=train.count-k-1
      const tier=seatTier(car,density,plan.count,banks,train)
      const x=39+step*k
      rect(p,x,112,step-3,64,['#24d0ed','#8fe57b','#ff7461'][tier],3)
      text(p,String(car+1),x+(step-3)/2,146,29,dark,step-9)
    }
    text(p,en?'Estimated from occupied seats':'좌석 이용 현황 기준',320,216,21,white,535)
    for(let i=0;i<3;i++){
      const x=110+166*i
      rect(p,x,250,26,24,['#24d0ed','#8fe57b','#ff7461'][i],3)
      text(p,(en?['Light','Normal','Busy']:['여유','보통','혼잡'])[i],x+77,264,23,white,86)
    }
    p.restore()
    return true
  }
  private notice(p:Ctx,d:BoardDisplay){
    const en=d.page%2===1
    const load=this.style==='cityHall'&&this.load(p,d)
    if(!load)campaign(p,Math.floor(d.page/2)+this.st.index,640,308)
    rect(p,0,308,640,52,'#ad160e')
    const loop=this.course.line.code==='K2'&&!en&&d.dest.endsWith(' 방면')
    const w=loop?153:94
    rect(p,0,308,w,52,'#e8edf8')
    text(p,loop?d.dest:en?'Notice':'알림',w/2,334,24,'#ad160e',w-16)
    const notice=this.style==='metro'&&(d.here||d.arriving)?d.status:
      en?'Please stand behind the yellow line':'안전선 안쪽에서 기다려 주시기 바랍니다'
    text(p,notice,320+w/2,334,24,yellow,610-w)
  }
  draw(p:Ctx,d:BoardDisplay){
    const kind=this.style
    p.save()
    rect(p,0,0,1280,360,dark)
    if(kind==='rail'||kind==='gyeongui')this.korail(p,d)
    else if(kind==='nine')this.nine(p,d)
    else if(singleBoard(this.course.line.code,this.st.stop.code)){
      // The texture atlas uses the same 1280 pixels as the twin sets.
      // The housing and visible screen are half as wide in the world.
      p.scale(2,1)
      if(kind==='bokjeong')this.bokjeong(p,d)
      else this.smrt(p,d)
      this.location(p,d)
    }
    else{
      const swapped=kind==='arex'||kind==='incheon'||(kind==='cityHall'&&this.st.stop.code==='132')
      p.save()
      if(swapped)p.translate(640,0)
      if(kind==='arex')this.airport(p,d)
      else{
        if(kind==='smrt')this.smrt(p,d)
        else if(kind==='incheon')this.incheon(p,d)
        else if(kind==='cityHall')this.cityHall(p,d)
        else if(kind==='metro')this.metro(p,d)
        else this.regional(p,d)
        this.location(p,d)
      }
      p.restore()
      if(!swapped)p.translate(640,0)
      this.notice(p,d)
      rect(p,swapped?631:-9,0,18,360,'#14171b')
    }
    p.restore()
  }
}
