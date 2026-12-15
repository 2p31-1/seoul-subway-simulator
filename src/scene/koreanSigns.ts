import type {Line,Stop} from '../lines.ts'
import type {Platform} from '../course.ts'
import {displayLine} from '../identity.ts'
import {readings} from './signReadings.ts'

type Ctx=CanvasRenderingContext2D
const blue='#07559d',ink='#181f26',white='#fcfcf8',yellow='#ffd327'
// As printed on the window board (Commons: Namwirye station 821.jpg).
export const namwiryeReading='南慰礼   ナムイレ'
// "Korail" and "Seoul" are the local faces preloaded by World. Prefer
// Hangul-capable system fonts before the bundled Japanese glyphs.
const system='"Apple SD Gothic Neo","Malgun Gothic","Noto Sans KR","Noto Sans CJK KR","NanumGothic"'
export function stationFont(rail:boolean,t:string){
  if(/[一-龥ァ-ヶ]/.test(t))return system+',"Noto Sans JP Variable",sans-serif'
  return (rail?'"Korail","Korail Round Gothic","Korail Round Gothic Bold"':'"Seoul","SeoulNamsan"')+','+system+',sans-serif'
}
export function isKorail(line:Line,code:string,outside=false){
  // Seoul Metro operates the original core of Line 1, Jichuk and Sadang.
  // Seoul express trains use the separate surface platforms at 133.
  return line.code.startsWith('K1')&&(!(+code>=124&&+code<=133)||code==='133'&&outside)
    ||line.code.startsWith('K3')&&+code<319||line.code.startsWith('K4')&&+code>=435
    ||displayLine(line.code).operator==='한국철도공사'
}

export function koreanSigns(line:Line,st:Platform,links:Line[]){
  const s=st.stop,rail=isKorail(line,s.code,st.outside),nine=line.code.startsWith('K9')
  const modern=nine&&+s.code>=931,metro=/^K[1-4]/.test(line.code)
  const capsule=metro&&!rail||line.code.startsWith('Kd')&&!st.outside
  const gangnam=line.code==='K2'&&s.code==='222'
  const namwirye=line.code==='K8'&&s.code==='821'
  const color=line.color,name=s.name,extra=namwirye?namwiryeReading:readings[name]??''
  const spaced=name.length===2?name.split('').join('  '):name
  const kwangwoon=rail&&s.code==='119'
  function label(p:Ctx,t:string,x:number,y:number,size:number,w:number,c=ink,weight=700){
    p.font=weight+' '+size+'px '+stationFont(rail,t)
    p.fillStyle=c;p.textAlign='center';p.textBaseline='middle';p.fillText(t,x,y,w)
  }
  function badge(p:Ctx,x:number,y:number,r:number,value=s.code,tint=color){
    p.fillStyle=tint;p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.fill()
    p.strokeStyle=white;p.lineWidth=r*.067;p.stroke()
    label(p,value,x,y+1,r*(value.length<3?1.19:.81),r*1.69,white)
  }
  function logo(p:Ctx,x:number,y:number,size:number){
    p.save();p.translate(x,y);p.transform(1,0,-.21,1,0,0)
    p.font='italic 900 '+size+'px Arial';p.fillStyle=white;p.textAlign='center'
    p.fillText('KORAIL',0,0,size*4.5);p.restore()
  }
  // Commons: 141 구로 Guro.JPG. The selected route determines whether
  // the southbound panel names Guil (142) or Gasan (P142).
  function guro(p:Ctx,side:number,prev?:Stop,next?:Stop){
    p.fillStyle='#093f8d';p.fillRect(0,0,1536,320)
    function caption(stop:Stop,x:number,main=false){
      const w=main?423:338,y=main?119:143
      p.fillStyle=white;p.fillRect(x-w/2,y,w,3);p.fillRect(x+19,y,3,main?68:52)
      badge(p,main?x-259:x,main?78:46,main?60:36,stop.code,'#1378ab')
      label(p,main?spaced:stop.name,x,main?68:113,main?100:50,w,white)
      if(stop.code==='P142'){
        label(p,'Gasan Digital',x-77,y+15,25,174,white,500)
        label(p,'Complex',x-77,y+41,25,174,white,500)
        label(p,'加山디지털',x+94,y+15,24,135,white,500)
        label(p,'團地',x+94,y+41,24,135,white,500)
        return
      }
      label(p,stop.en,x-w*.23,y+(main?38:30),main?58:33,w*.51,white,500)
      label(p,readings[stop.name]?.split(' ')[0]??'',x+w*.28,y+(main?38:30),main?58:30,w*.41,white,500)
    }
    caption(s,768,true)
    if(prev)caption(prev,768-side*526)
    if(next)caption(next,768+side*526)
    p.fillStyle=yellow;p.fillRect(67,211,1402,23)
    if(next){
      p.save();p.translate(768+side*701,211);p.scale(side,1)
      p.fill(new Path2D('M0 0L-58 57H-96L-39 0Z'));p.restore()
    }
    logo(p,768,279,40)
  }
  function adjacent(p:Ctx,current:Stop|undefined,dir:number,forward:boolean){
    if(!current)return
    const x=768+dir*(rail&&!capsule?563:581)
    const hue=modern||rail&&!capsule||capsule&&metro?white:ink
    if(rail&&!capsule){
      badge(p,x-dir*148,134,43,current.code)
      label(p,current.name,x,108,51,187,hue)
      label(p,current.en,x,164,28,193,hue,500)
    }else{
      const stripe=!nine&&!capsule
      label(p,current.name,x,138,49,215,stripe?white:hue)
      label(p,current.en,x,188,26,224,stripe?white:hue,500)
    }
    if(!forward)return
    p.save();p.translate(rail&&!capsule?768+dir*711:x+dir*144,rail&&!capsule?229:159);p.scale(dir,1)
    p.fillStyle=rail&&!capsule?yellow:nine?color:capsule&&!metro?ink:white
    p.fill(new Path2D('M-32 -38 L12 0 L-32 38 L-7 38 L37 0 L-7 -38 Z'));p.restore()
  }
  function board(p:Ctx,side:number,prev?:Stop,next?:Stop){
    if(rail&&s.code==='141')return guro(p,side,prev,next)
    p.fillStyle=rail&&!capsule?blue:modern?'#22262b':white;p.fillRect(0,0,1536,320)
    if(rail&&!capsule){
      p.fillStyle=yellow;p.fillRect(54,219,1428,19)
      badge(p,521,113,75)
      label(p,spaced,838,78,94,415,white)
      label(p,s.en,836,152,39,452,white)
      label(p,extra,836,192,28,443,white,500)
      logo(p,768,281,40)
    }else if(nine){
      const hue=modern?white:ink
      p.fillStyle=color;p.fillRect(0,281,1536,18)
      badge(p,481,154,81)
      label(p,name,823,93,105,493,hue)
      label(p,s.en,823,180,46,495,hue,500)
      label(p,extra,823,234,34,495,hue,500)
      if(st.siding==='inner'||st.siding==='outer')
        label(p,st.siding==='inner'?'급행 Express':'일반 Local',1354,248,32,266,hue)
    }else if(capsule){
      p.fillStyle=color;p.fillRect(0,76,1536,164)
      p.beginPath();p.roundRect(328,14,880,292,146)
      p.fillStyle=white;p.fill();p.lineWidth=27;p.strokeStyle=color;p.stroke()
      badge(p,487,160,106)
      if(name==='잠실'||name==='삼성'){
        label(p,spaced,778,106,93,240)
        label(p,name==='잠실'?'(송파구청)':'(무역센터)',1017,121,39,190)
      }else label(p,spaced,865,104,96,470)
      label(p,s.en,865,189,43,473)
      label(p,extra,865,242,32,467,ink,500)
    }else{
      p.fillStyle=color;p.fillRect(0,86,1536,141)
      p.fillStyle=white;p.fill(new Path2D('M355 80L434 257H1102L1181 80Z'))
      p.fillStyle=color;p.beginPath();p.roundRect(651,-69,234,158,67);p.fill()
      badge(p,768,54,47)
      label(p,name,768,162,99,545)
      label(p,s.en,768,242,43,575)
      label(p,extra,768,294,29,598,ink,500)
    }
    adjacent(p,prev,-side,false);adjacent(p,next,side,true)
  }
  function pillar(p:Ctx){
    const dark=rail&&!capsule||modern,hue=dark?white:ink
    p.fillStyle=rail&&!capsule?blue:modern?ink:white;p.fillRect(0,0,384,512)
    p.strokeStyle=rail&&!capsule?white:color;p.lineWidth=9;p.strokeRect(9,9,366,494)
    badge(p,192,126,84)
    label(p,spaced,192,286,89,327,hue)
    label(p,s.en,192,375,47,339,hue)
    label(p,extra,192,441,31,336,hue,500)
  }
  function exit(p:Ctx){
    // Kwangwoon (Commons: Seongbuk station exit sign.JPG) has an
    // arrow on yellow. Gangnam has a separate transfer sign before the stairs.
    const combined=!gangnam&&links.length>0
    p.fillStyle=yellow;p.fillRect(0,0,1024,256)
    if(!gangnam){
      p.fillStyle=ink;p.fill(new Path2D('M78 211V93L25 146V106L92 39L159 106V146L106 93V211Z'))
    }
    label(p,'나가는 곳',combined?374:gangnam?393:482,130,combined?103:152,combined?397:588,ink,600)
    const x=combined?651:895
    label(p,'Exit',x,89,combined?61:90,combined?121:209,ink,500)
    label(p,'出口',x,169,combined?47:69,combined?117:198,ink,500)
    if(!combined)return
    p.fillStyle=rail?blue:'#1e2328';p.fillRect(733,0,291,256)
    label(p,'갈아타는 곳',878,49,48,262,white)
    label(p,'Transfer',878,101,34,260,white,500)
    const routes=links.slice(0,4),step=Math.min(114,269/routes.length)
    routes.forEach((l,i)=>badge(p,878+(i-(routes.length-1)/2)*step,185,step*.46,displayLine(l.code).short,l.color))
  }
  // 20260808 2호선 강남역 내선순환 승강장.jpg. The transfer passage
  // lies towards Yeoksam, independently of the direction of travel.
  function gangnamGuide(p:Ctx,dir:number,stairsSide:number){
    p.fillStyle='#202229';p.fillRect(0,0,1280,256)
    p.fillStyle=white
    p.fill(new Path2D(dir>0?'M118 116V90A36 36 0 0 0 46 90V159L18 131V159L56 197L94 159V131L66 159V90A16 16 0 0 1 98 90V116Z':
      'M55 206V89L17 127V98L65 50L113 98V127L75 89V206Z'))
    const transfer=links.find(l=>l.code==='Kg')
    badge(p,202,128,68,'신분당',transfer?.color??'#b81c42')
    label(p,'갈아타는 곳',435,97,60,299,white)
    label(p,'Transfer  换乘  乗り換え',435,166,32,299,white,500)
    p.fillStyle=yellow;p.fillRect(609,13,333,230)
    label(p,'나가는 곳',776,98,68,298,ink,600)
    label(p,'Exit      出口',776,176,42,294,ink,500)
    for(const [i,n] of ['1','12'].entries()){
      const x=997+i*105
      p.fillStyle=yellow;p.fillRect(x-30,97,60,62)
      label(p,n,x,129,46,55)
    }
    label(p,'…',1050,128,36,37,white)
    p.save();p.translate(1201,128);p.scale(stairsSide,1);p.fillStyle=white
    p.fill(new Path2D('M-61 66V48H-27V20H6V-8H39V-36H58V10H24V38H-9V66Z M-62 -4L-18 -48H-51V-67H14V-2H-5V-35L-49 9Z'))
    p.restore()
  }
  function stationFace(p:Ctx){
    p.fillStyle=blue;p.fillRect(0,0,1280,256)
    label(p,name+'역',640,98,155,792,white)
    label(p,s.en+' Station',640,212,53,781,white,500)
    logo(p,131,61,54)
  }
  function platform(p:Ctx,number:string,next:Stop|undefined,last:Stop,dir:number){
    p.fillStyle=rail?blue:ink;p.fillRect(0,0,1280,256)
    p.fillStyle=white;p.fillRect(0,0,188,256)
    label(p,number,94,127,170,149)
    badge(p,292,120,75,displayLine(line.code).short)
    const loop=line.code==='K2'
    const terminal=loop?(dir>0?'내선순환':'외선순환'):last.name+' 방면'
    const english=loop?(dir>0?'Inner Circle':'Outer Circle'):last.en
    const via=next&&next.name!==last.name
    label(p,(via?next.name+' · ':'')+terminal,816,84,74,826,white)
    label(p,'For '+(via?next.en+' & ':'')+english,816,176,41,827,white,500)
    p.fillStyle=rail?yellow:color;p.fillRect(188,243,1092,13)
  }
  function header(p:Ctx,side=1,prev?:Stop,next?:Stop){
    // Directional door lintels include the adjacent station numbers.
    // Keep the fare gates and exit arrows on the suspended signs.
    if(gangnam||kwangwoon||namwirye){
      p.fillStyle=gangnam?'#f2f3f1':'#e7e8e3';p.fillRect(0,0,768,128)
      if(!namwirye){p.fillStyle=color;p.fillRect(0,116,768,12)}
      badge(p,kwangwoon?481:290,48,25)
      const middle=kwangwoon?371:408
      label(p,name,middle,33,46,146)
      label(p,kwangwoon?'Kwangwoon Univ.':s.en,middle,72,21,170)
      label(p,extra,middle,96,16,175,ink,500)
      for(const [station,o] of [[prev,-side],[next,side]] as const){
        if(!station)continue
        const x=384+o*249,hue=station===next?ink:'#61656b'
        badge(p,x+(kwangwoon?63:-63),53,18,station.code)
        label(p,station.name,x,48,30,86,hue)
        label(p,station.en,x,76,17,126,hue,600)
        label(p,readings[station.name]??'',x,96,13,134,hue,500)
      }
      if(next){
        p.save();p.translate(384+side*355,53);p.scale(side,1);p.fillStyle=ink
        p.fill(new Path2D('M-17 -3H6L-5 -15H4L19 0L4 15H-5L6 3H-17Z'));p.restore()
      }
      return
    }
    p.fillStyle=rail?'#e7e8e3':ink;p.fillRect(0,0,768,128)
    if(rail){p.fillStyle=blue;p.fillRect(0,118,768,10)}
    badge(p,84,64,53)
    label(p,name,301,66,73,278,rail?ink:white)
    label(p,s.en,596,64,45,270,rail?ink:white,500)
  }
  return {board,pillar,exit,stationFace,header,platform,gangnamGuide,directional:gangnam||kwangwoon||namwirye}
}

// Original square poster artwork for the paired wall frames. The route
// diagram has its own wide frame on the platform side of the columns.
export function poster(p:Ctx,id:number){
  const c=(x:number,y:number,r:number,color:string)=>{
    p.fillStyle=color;p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.fill()
  }
  function copy(t:string,x:number,y:number,size:number,col:string=ink,w=459){
    p.font='800 '+size+'px '+stationFont(false,t)
    p.textAlign='center';p.textBaseline='middle';p.fillStyle=col;p.fillText(t,x,y,w)
  }
  const fill=(x:number,y:number,w:number,h:number,col:string)=>{p.fillStyle=col;p.fillRect(x,y,w,h)}
  if(id===0||id===2){
    const sea=id===0
    const g=p.createLinearGradient(0,0,0,346)
    g.addColorStop(0,sea?'#90e1e7':'#ffd4e3');g.addColorStop(1,sea?'#fff5c3':'#ffbb76')
    p.fillStyle=g;p.fillRect(0,0,512,512)
    c(354,265,67,'#fff4d0')
    copy(sea?'바다로 가는 전철':'이번 주말엔',256,63,46)
    copy(sea?'오이도':'한강 산책',256,154,96,sea?'#084074':'#962a56')
    for(let i=0;i<3;i++){
      const y=296+i*27
      p.fillStyle=sea?['#4abfc5','#028da6','#086992'][i]:['#bb7087','#81446a','#492e54'][i]
      p.beginPath();p.moveTo(0,512)
      for(let x=0;x<=512;x+=4)p.lineTo(x,y+Math.sin(x*.016+i*4)*18+Math.cos(x*.026+i)*12)
      p.lineTo(512,512);p.fill()
    }
    if(sea){
      fill(120,236,6,103,white)
      p.fillStyle=white;p.fill(new Path2D('M132 233L182 323H132Z M111 257V321H82Z M70 332H201L177 352H88Z'))
    }else{
      fill(367,230,8,63,ink);fill(370,192,2,57,ink);fill(360,231,23,14,ink)
      fill(0,310,512,10,ink)
      for(let i=0;i<6;i++)fill(32+91*i,319,16,41,ink)
    }
    copy(sea?'4호선 · 수인분당선':'여의나루역에서 만나요',256,410,36,white)
    copy('수 도 권   전 철   여 행',256,465,22,white)
  }else{
    const safety=id===1
    const bg=safety?'#ffc637':'#21386c',fg=safety?ink:white
    fill(0,0,512,512,bg)
    for(let i=0;i<14;i++)fill(i*39,0,22,16,fg)
    copy(safety?'출입문이 닫힐 때':'책 한 권으로',256,83,46,fg)
    copy(safety?'잠깐!':'떠나는 여행',256,168,84,fg)
    if(safety){
      for(const x of [149,268]){
        fill(x,228,95,153,white);fill(x+14,241,67,72,'#3e5a6c')
      }
      c(256,326,62,'#de3c29');copy('!',256,331,99,white)
    }else{
      c(256,305,105,'#407ab1')
      p.fillStyle=white;p.fill(new Path2D('M118 246Q199 239 251 273V386Q200 353 118 359Z M394 246Q313 239 261 273V386Q312 353 394 359Z'))
      fill(340,246,18,47,'#e05846')
    }
    copy(safety?'다음 열차를 이용해 주세요':'우리 동네 도서관',256,458,35,fg)
  }
}
