import type {Line,Stop} from '../lines.ts'
import type {Platform} from '../course.ts'
import {displayLine} from '../identity.ts'
import {readings} from './signReadings.ts'

type Ctx=CanvasRenderingContext2D
const blue='#07559d',ink='#181f26',white='#fcfcf8',yellow='#ffd327'
export function isKorail(line:Line,code:string){
  // Seoul Metro operates the original core of Line 1, Jichuk and Sadang.
  return line.code.startsWith('K1')&&!(+code>=124&&+code<=133)
    ||line.code.startsWith('K3')&&+code<319||line.code.startsWith('K4')&&+code>=435
    ||displayLine(line.code).operator==='한국철도공사'
}

export function koreanSigns(line:Line,st:Platform,links:Line[]){
  const s=st.stop,rail=isKorail(line,s.code),nine=line.code.startsWith('K9')
  const modern=nine&&+s.code>=931,metro=/^K[1-4]/.test(line.code)
  const capsule=metro&&!rail||line.code.startsWith('Kd')&&!st.outside
  const color=line.color,name=s.name,extra=readings[name]??''
  const spaced=name.length===2?name.split('').join('  '):name
  const family=(rail?'"Korail","Korail Round Gothic Bold"':'"Seoul"')+',"Apple SD Gothic Neo","Noto Sans KR",sans-serif'
  function label(p:Ctx,t:string,x:number,y:number,size:number,w:number,c=ink,weight=700){
    const cjk=/[一-龥ァ-ヶ]/.test(t)
    p.font=weight+' '+size+'px '+(cjk?'"Apple SD Gothic Neo","Noto Sans CJK KR",sans-serif':family)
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
      if(name==='잠실'){
        label(p,'잠  실',778,106,93,240)
        label(p,'(송파구청)',1017,121,39,190)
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
    const field=rail?blue:'#1e2328'
    p.fillStyle=field;p.fillRect(0,0,1024,256)
    p.fillStyle=yellow;p.fillRect(9,9,531,238)
    p.fillStyle=ink;p.fill(new Path2D('M78 198V103L46 135L25 113L94 44L163 113L142 135L110 103V198Z'))
    label(p,'나가는 곳',355,96,79,326)
    label(p,rail?'Exit   出口':'Way Out   出口',355,183,43,334)
    if(links.length){
      label(p,'갈아타는 곳',780,62,54,394,white)
      label(p,'Transfer',780,117,30,260,white,500)
      const routes=links.slice(0,4)
      routes.forEach((l,i)=>badge(p,780+(i-(routes.length-1)/2)*107,190,45,displayLine(l.code).short,l.color))
    }else{
      label(p,'개찰구',778,94,70,360,white)
      label(p,'Ticket Gates',778,176,43,364,white,500)
    }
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
  function header(p:Ctx){
    p.fillStyle=rail?'#e7e8e3':ink;p.fillRect(0,0,768,128)
    if(rail){p.fillStyle=blue;p.fillRect(0,118,768,10)}
    badge(p,84,64,53)
    label(p,name,301,66,73,278,rail?ink:white)
    label(p,s.en,596,64,45,270,rail?ink:white,500)
  }
  return {board,pillar,exit,stationFace,header,platform}
}

// Original square poster artwork for the paired wall frames. The route
// diagram has its own wide frame on the platform side of the columns.
export function poster(p:Ctx,id:number){
  const c=(x:number,y:number,r:number,color:string)=>{
    p.fillStyle=color;p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.fill()
  }
  function copy(t:string,x:number,y:number,size:number,col:string=ink,w=459){
    p.font='800 '+size+'px "Seoul","Apple SD Gothic Neo","Noto Sans KR",sans-serif'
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
