import type {Course,Platform} from '../course.ts'
import {type Network,isToei,type Line,type Stop,mainCode} from '../lines.ts'
import {canvasMap,font,latin,type Surfaces} from './materials.ts'
import {displayLine,drawMark,drawOperator} from '../identity.ts'
import {signText} from '../seoul/ko.ts'
import {isEnglish,isKorean} from '../i18n.ts'
type Ctx=CanvasRenderingContext2D
const text=(c:Ctx,t:string,x:number,y:number,size:number,col:string,w:number,align:CanvasTextAlign='center',weight=700,en=false)=>{
  c.fillStyle=col;c.font=weight+' '+size+'px '+(en?latin:font)
  c.textAlign=align;c.textBaseline='middle';c.fillText(isKorean()?signText(t):t,x,y,w)
}
function disc(c:Ctx,line:Line,x:number,y:number,r:number,txt:string){
  drawMark(c,txt,x,y,r*.96,line.color)
}
const arrow=(c:Ctx,x:number,y:number,dir:number,size:number,col:string)=>{
  c.save();c.translate(x,y);c.rotate(dir);c.fillStyle=col
  const p= new Path2D('M-1 -.16H.39L0 -.56L.29 -.83L1.04 0L.29 .83L0 .56L.39 .16H-1Z')
  c.scale(size,size);c.fill(p);c.restore()
}
export function signs(kit:Surfaces,c:Course,st:Platform,net:Network,queue?:(()=>string)[]){
  const keys:string[]=[]
  const code=st.stop.code,line=c.line
  const route=displayLine(line.code)
  const korean=line.code.startsWith('K')
  const korail=line.code.startsWith('K1')&&!(+code>=124&&+code<=133)
    ||line.code.startsWith('K3')&&+code<319||line.code.startsWith('K4')&&+code>=435
    ||route.operator==='한국철도공사'
  const toei=isToei(line.code)
  const dark=toei?'#122e3e':'#111e35',ivory='#f4f6f0'
  const next=c.stations[st.index+1]?.stop
  const prev=c.stations[st.index-1]?.stop
  const times=c.track.service?.times
  const last=(times&&c.stations.findLast(s=>times[s.i])||c.stations.at(-1)!).stop
  const transfers=(name:string)=>Object.values(net).filter(l=>l.code!=='Mb'&&l.stops.some(s=>s.name===name))
    .filter((l,i,list)=>mainCode(l.code)!==mainCode(line.code)&&list.findIndex(a=>mainCode(a.code)===mainCode(l.code))===i)
  const links=transfers(st.stop.name)
  const make=(id:string,w:number,h:number,draw:(ctx:Ctx,w:number,h:number)=>void,brightness=.97)=>{
    const key=code+'_'+st.index+'_'+id
    keys.push(key)
    const paint=()=>kit.sign(key,canvasMap(w,h,draw),brightness)
    if(queue)queue.push(paint)
    else paint()
    return key
  }
  const lowerNumbers=['T','F','Y','N','Z','Mb'].includes(line.code)
  const number=st.platform??((c.dir===1)===lowerNumbers?'1':'2')
  const name=make('name',1536,320,(p,w,h)=>{
    const s=st.stop,side=-c.doorSide(st)
    if(line.code.startsWith('K')){
      if(s.name==='성수'){
        p.fillStyle='#097046';p.fillRect(0,0,w,h)
        p.fillStyle='#efeee5';p.beginPath();p.roundRect(25,25,w-50,h-50,135);p.fill()
        disc(p,line,182,160,112,code)
        text(p,'성   수',838,118,109,dark,624)
        text(p,'Seongsu   聖水',838,222,55,dark,682)
        return
      }
      const nine=line.code.startsWith('K9')
      if(nine||korail){
        const night=korail||Number(code)>=931
        const ink=night?'#fff':dark
        p.fillStyle=night?korail?'#144887':'#242628':'#efede7';p.fillRect(0,0,w,h)
        if(korail){
          p.fillStyle='#f4bd43';p.fillRect(0,223,w,12)
          text(p,'한국철도',w/2,280,34,ink,260)
        }
        if(korail){
          p.fillStyle='#fff';p.beginPath();p.arc(w/2-300,109,60,0,2*Math.PI);p.fill()
        }
        disc(p,line,w/2-300,109,58,code)
        text(p,korail&&s.name.length===2?s.name.split('').join('  '):s.name,w/2,97,91,ink,455)
        text(p,s.en,w/2,177,37,ink,524)
        for(const [station,direction] of [[prev,-side],[next,side]] as const){
          if(!station)continue
          const x=w/2+direction*584
          text(p,station.name,x,112,48,ink,219)
          text(p,station.en,x,176,24,ink,250)
          if(station===next)arrow(p,x+direction*126,112,direction<0?Math.PI:0,28,ink)
        }
        if(nine){
          text(p,'9호선',w/2,276,31,night?'#ddc487':'#806a46',176)
          if(['가양','마곡나루','동작'].includes(s.name))text(p,st.siding==='inner'?'급행  Express':'일반  Local',w/2+328,276,31,ink,302)
        }
        return
      }
      p.fillStyle='#edece6';p.fillRect(0,0,w,h)
      p.fillStyle=line.color;p.fillRect(0,103,w,113)
      if(+line.code[1]<5){
        p.beginPath();p.roundRect(314,18,908,284,142)
        p.fillStyle='#fafaf4';p.fill();p.lineWidth=25;p.strokeStyle=line.color;p.stroke()
        disc(p,line,465,157,106,s.code)
        text(p,s.name,859,129,92,dark,533)
        text(p,s.en,861,215,42,dark,539)
      }else{
        p.fillRect(w*.45,0,156,h)
        disc(p,line,w/2,49,47,s.code)
        text(p,s.name,w/2,157,76,'#fff',650)
        text(p,s.en,w/2,256,36,dark,552)
      }
      for(const [station,direction] of [[prev,-side],[next,side]] as const){
        if(!station)continue
        const x=w/2+direction*624
        text(p,station.name,x,160,46,'#fff',242)
        text(p,station.en,x,254,23,dark,245)
        if(station===next)arrow(p,x,69,direction<0?Math.PI:0,34,line.color)
      }
      return
    }
    p.fillStyle=ivory;p.fillRect(0,0,w,h)
    p.fillStyle=dark;p.fillRect(0,203,w,118)
    p.fillStyle=line.color;p.fillRect(0,184,w,19)
    disc(p,line,118,94,76,s.code)
    drawOperator(p,line.code,283,72,40)
    text(p,route.operator,283,138,22,dark,161,'center',650)
    text(p,s.name,w/2,75,91,dark,738)
    text(p,s.en,w/2,148,43,dark,738,'center',570,true)
    if(links.length){
      links.slice(0,4).reverse().forEach((l,i)=>disc(p,l,w-55-i*74,96,34,mainCode(l.code)))
    }
    function sideLabel(stop:Stop|undefined,dir:number,major:boolean){
      if(!stop)return
      const x=dir>0?w-147:147,align=dir>0?'right':'left'
      text(p,stop.name,x,240,45,'#fff',485,align,600)
      text(p,stop.en,x,288,27,'#e5ecf4',484,align,540,true)
      disc(p,line,dir>0?w-72:72,260,45,stop.code)
      if(major)arrow(p,w/2+dir*125,261,dir>0?0:Math.PI,44,line.color)
    }
    sideLabel(next,side,true);sideLabel(prev,-side,false)
  })
  const pole=make('column',256,1024,(p,w,h)=>{
    if(line.code.startsWith('K')){
      p.fillStyle=line.color;p.fillRect(0,0,w,h)
      p.fillStyle=ivory;p.fillRect(10,8,w-20,h-16)
      disc(p,line,128,160,87,code)
      text(p,st.stop.name,128,386,78,dark,215)
      text(p,st.stop.en,128,475,31,dark,217)
      text(p,'↓',128,674,86,line.color,156)
      text(p,next?.name??'종착',128,815,52,dark,221)
      return
    }
    p.fillStyle=dark;p.fillRect(0,0,w,h)
    p.fillStyle=line.color;p.fillRect(0,0,w,34)
    disc(p,line,w/2,151,89,code)
    const size=Math.min(102,595/st.stop.name.length)
    ;[...st.stop.name].forEach((char,i)=>text(p,char,w/2,548+(i-(st.stop.name.length-1)/2)*size,size*.94,'#fff',183))
    text(p,st.stop.en,w/2,920,27,'#fff',232,'center',510,true)
    p.fillStyle=line.color;p.fillRect(0,989,w,35)
  },.71)
  const platform=make('platform',1280,256,(p,w,h)=>{
    p.fillStyle=dark;p.fillRect(0,0,w,h)
    if(korean){
      p.fillStyle=korail?'#0e4385':'#17212b';p.fillRect(0,0,w,h)
      p.fillStyle=ivory;p.fillRect(0,0,188,h)
      text(p,number,94,129,172,dark,150,'center',780,true)
      disc(p,line,291,122,73,line.code)
      const via=next&&next.name!==last.name
      text(p,(via?next.name+' · ':'')+last.name+' 방면',395,88,74,ivory,830,'left')
      text(p,'For '+(via?next.en+' & ':'')+last.en,396,179,40,'#e5edf1',832,'left',520,true)
      p.fillStyle=korail?'#eaa63c':line.color;p.fillRect(188,h-13,w-188,13)
      return
    }
    p.fillStyle=line.color;p.fillRect(0,211,w,45);p.fillRect(0,0,174,h)
    text(p,number,87,120,184,'#121c26',150,'center',780,true)
    disc(p,line,279,107,75,line.code)
    text(p,(next?.name??last.name)+(next&&next.name!==last.name?'・'+last.name:'')+' 方面',386,69,62,'#fff',842,'left')
    text(p,'For '+(next?.en&&next.name!==last.name?next.en+' & ':'')+last.en,389,156,36,'#d7e4f6',842,'left',490,true)
    text(p,route.name,202,232,29,dark,427,'left',750)
    text(p,route.en,w-25,233,27,dark,544,'right',690,true)
  },1.23)
  const exit=make('exit',1024,256,(p,w,h)=>{
    if(korean){
      p.fillStyle='#16212b';p.fillRect(0,0,w,h)
      p.fillStyle='#ffd032';p.fillRect(0,0,18,h)
      arrow(p,119,126,-Math.PI/2,65,'#ffd032')
      text(p,'나가는 곳',214,91,75,'#ffd032',314,'left')
      text(p,'Way Out',217,183,45,'#ffd032',302,'left',600,true)
      p.fillStyle='#939da8';p.fillRect(578,29,3,198)
      text(p,links.length?'갈아타는 곳':'개찰구',625,76,57,ivory,357,'left')
      if(links.length)links.slice(0,4).forEach((l,i)=>disc(p,l,664+i*90,175,41,l.code))
      else text(p,'Ticket Gates',629,175,44,ivory,349,'left',600,true)
      return
    }
    p.fillStyle='#ffda27';p.fillRect(0,0,w,h)
    arrow(p,101,123,-Math.PI/2,71,'#101219')
    text(p,'出口',199,86,100,'#101219',310,'left')
    text(p,'Exit',207,192,51,'#101219',270,'left',620,true)
    p.fillStyle='#101219';p.fillRect(475,35,5,186)
    if(links.length){
      text(p,'のりかえ',539,73,50,dark,395,'left')
      links.slice(0,4).forEach((l,i)=>disc(p,l,590+i*111,167,48,l.code))
    }else{
      text(p,'改札口',545,82,74,dark,380,'left')
      text(p,'Ticket Gates',549,181,43,dark,391,'left',520,true)
    }
  },1.18)
  const map=make('map',2048,512,(p,w,h)=>{
    p.fillStyle='#eef1ed';p.fillRect(0,0,w,h)
    p.fillStyle=dark;p.fillRect(0,0,w,88)
    disc(p,line,63,44,36,line.code)
    text(p,route.name,116,42,43,'#fff',430,'left')
    drawOperator(p,line.code,w/2-146,44,34)
    text(p,route.operator,w/2+34,42,35,'#f4f7f5',284,'center',700)
    text(p,route.en,w-39,46,33,'#fff',552,'right',600,true)
    const order=c.doorSide(st)===1?[...c.stations].reverse():c.stations
    const delta=(w-125)/(order.length-1)
    p.fillStyle=line.color;p.fillRect(62,320,w-125,24)
    order.forEach((item,i)=>{
      const x=i*delta+62
      const hot=item.index===st.index
      if(hot){
        p.fillStyle='#e54929';p.beginPath();p.moveTo(x,292);p.lineTo(x-21,268);p.lineTo(x+21,268);p.fill()
      }
      const size=Math.min(31,143/item.stop.name.length)
      ;[...item.stop.name].forEach((a,k)=>text(p,a,x,138+k*size,size,hot?'#b72718':'#101923',delta-4))
      disc(p,line,x,331,Math.min(34,delta*.4),item.stop.code)
      const options=transfers(item.stop.name)
      options.slice(0,3).forEach((l,k)=>disc(p,l,x,392+k*43,20,l.code))
    })
  },.79)
  const led=make('led',1024,256,(p,w,h)=>{
    p.fillStyle='#060b0b';p.fillRect(0,0,w,h)
    const express=line.code==='K9X'||times&&c.stations.some((s,i,list)=>!times[s.i]&&i>0&&times[list[i-1].i]&&i<list.findLastIndex(t=>times[t.i]))
    text(p,korean?'이번':'先発',22,62,56,'#de8131',143,'left')
    text(p,korean?express?'급행':'일반':'各駅停車',205,62,57,express?'#ff6335':'#50e298',271,'left')
    text(p,last.name,750,62,61,'#f99730',503)
    text(p,express?'Express':'Local',208,168,47,'#73d898',266,'left',570,true)
    text(p,last.en,753,167,49,'#de8131',497,'center',580,true)
    for(let i=0;i<h;i+=5){p.fillStyle='#0008';p.fillRect(0,i,w,1.4)}
    for(let i=0;i<w;i+=5){p.fillStyle='#0006';p.fillRect(i,0,1,h)}
  },1.8)
  const stopBoard=(p:Ctx,w:number,h:number)=>{
    p.fillStyle='#f4f4e9';p.fillRect(0,0,w,h)
    if(korean){
      p.fillStyle='#14161b';p.fillRect(5,5,w-10,h-10)
      text(p,String(line.train.count),128,101,161,'#fff',206,'center',800,true)
      text(p,'정차위치',128,214,42,'#ffce39',211)
      return
    }
    p.fillStyle='#18202c';p.fillRect(5,5,246,246)
    if(isEnglish()){
      text(p,'停',128,74,119,'#f2f1e9',213)
      text(p,'STOP',128,169,70,'#f2f1e9',215,'center',800,true)
    }else text(p,'停',128,112,166,'#f2f1e9',213)
    p.fillStyle=line.color;p.fillRect(0,214,256,42)
  }
  const stop=make('stop',256,256,stopBoard,.74)
  const refreshLanguage=()=>{
    // Queued signs pick up the current language when first painted.
    if(!kit.has(stop))return
    const texture=kit.material(stop).map!
    const canvas=texture.image as HTMLCanvasElement
    stopBoard(canvas.getContext('2d')!,canvas.width,canvas.height)
    texture.needsUpdate=true
  }
  const car=make('car',512,160,(p,w,h)=>{
    p.fillStyle=dark;p.fillRect(0,0,w,h)
    p.fillStyle=line.color;p.fillRect(0,0,100,h)
    text(p,'1',48,78,108,'#161a22',84)
    text(p,'号車　優先席',121,57,41,'#fff',358,'left')
    text(p,'Car 1   Priority Seats',125,113,27,'#d2dfed',344,'left',540,true)
  },.72)
  const operator=make('operator',640,174,(p,w,h)=>{
    p.fillStyle='#f5f5f0';p.fillRect(0,0,w,h)
    if(korail){
      p.save();p.transform(1,0,-.18,1,18,0)
      text(p,'KORAIL',320,91,143,'#144a95',581,'center',900,true)
      p.restore()
      return
    }
    drawOperator(p,line.code,87,h/2,72)
    text(p,route.operator,393,63,63,dark,403,'center',760)
    text(p,route.operatorEn,393,128,32,dark,404,'center',580,true)
    for(const px of [10,w-10])for(const py of [10,h-10]){
      p.fillStyle='#788088';p.beginPath();p.arc(px,py,4,0,Math.PI*2);p.fill()
    }
  },.73)
  const header=korean?make('header',768,128,(p,w,h)=>{
    p.fillStyle='#12191b';p.fillRect(0,0,w,h)
    p.lineWidth=5;p.strokeStyle='#918449';p.strokeRect(6,6,w-12,h-12)
    text(p,st.stop.name,w*.26,62,78,'#ff972f',w*.4)
    text(p,st.stop.en,w*.725,65,53,'#ffb338',w*.46,'center',650,true)
    for(let i=0;i<w;i+=6){p.fillStyle='#0006';p.fillRect(i,0,1.1,h)}
    for(let i=0;i<h;i+=6){p.fillStyle='#0007';p.fillRect(0,i,w,1.4)}
  },1.4):undefined
  const mall=st.stop.name==='용산'?make('mall',768,320,(p,w,h)=>{
    p.fillStyle='#333843';p.fillRect(0,0,w,h)
    text(p,'IPARK',w/2,119,177,ivory,w*.87,'center',650,true)
    text(p,'M A L L',w/2,251,63,ivory,w*.72,'center',540,true)
  }):undefined
  return {name,pole,platform,exit,map,led,stop,car,operator,mall,header,korail,refreshLanguage,dispose:()=>kit.remove(keys)}
}
