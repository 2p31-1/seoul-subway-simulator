import {StationBoard} from './board.ts'
import {nineSigns} from './nine-signs.ts'
import {FrontSide} from 'three'
import {isKorail,koreanSigns,namwiryeReading,poster,stationFont} from './koreanSigns.ts'
import type {Course,Platform} from '../course.ts'
import {type Network,isToei,type Line,type Stop,mainCode} from '../lines.ts'
import {canvasMap,font,latin,type Surfaces} from './materials.ts'
import {displayLine,drawMark,drawOperator} from '../identity.ts'
import {signText} from '../seoul/ko.ts'
import {readings} from './signReadings.ts'
import {isEnglish,isKorean} from '../i18n.ts'
type Ctx=CanvasRenderingContext2D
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
  const korail=isKorail(line,code,st.outside)
  const text=(p:Ctx,t:string,x:number,y:number,size:number,col:string,w:number,align:CanvasTextAlign='center',weight=700,en=false)=>{
    const value=isKorean()?signText(t):t
    p.fillStyle=col;p.font=weight+' '+size+'px '+(en?latin:korean?stationFont(korail,value):font)
    p.textAlign=align;p.textBaseline='middle';p.fillText(value,x,y,w)
  }
  const toei=isToei(line.code)
  const dark=toei?'#122e3e':'#111e35',ivory='#f4f6f0'
  const loop=line.code==='K2'&&c.stations[0].stop.code===c.stations.at(-1)?.stop.code
  const next=c.stations[st.index+1]?.stop??(loop?c.stations[1].stop:undefined)
  const prev=c.stations[st.index-1]?.stop??(loop?c.stations.at(-2)?.stop:undefined)
  const times=c.track.service?.times
  const last=(times&&c.stations.findLast(s=>times[s.i])||c.stations.at(-1)!).stop
  const transfers=(stop:Stop)=>Object.values(net).filter(l=>stop.transfers?stop.transfers.includes(mainCode(l.code)):l.code!=='Mb'&&l.stops.some(s=>s.name===stop.name))
    .filter((l,i,list)=>mainCode(l.code)!==mainCode(line.code)&&list.findIndex(a=>mainCode(a.code)===mainCode(l.code))===i)
  const links=transfers(st.stop)
  const ko=korean?koreanSigns(line,st,links):undefined
  const kh=line.code==='Kh'
  const gangnam=line.code==='K2'&&code==='222'
  const namwirye=line.code==='K8'&&code==='821'
  const square=gangnam||namwirye
  const make=(id:string,w:number,h:number,draw:(ctx:Ctx,w:number,h:number)=>void,brightness=.97)=>{
    const key=code+'_'+st.index+'_'+id
    keys.push(key)
    const paint=()=>{
      kit.sign(key,canvasMap(w,h,draw),brightness)
      if(korean){
        // The reverse of a passenger-facing sign must not show through
        // the screen doors. Two-sided frames have a separate face per side.
        const material=kit.material(key)
        material.side=FrontSide
        if(id==='warning'||id==='lift-name')material.alphaTest=.48
      }
      return key
    }
    if(queue)queue.push(paint)
    else paint()
    return key
  }
  const lowerNumbers=['T','F','Y','N','Z','Mb'].includes(line.code)
  const number=st.platform??((c.dir===1)===lowerNumbers?'1':'2')
  // Underground boards face the train from the left tunnel wall even
  // when the island and the passenger doors are on the opposite side.
  const direction=code==='A05'&&line.code==='Ke'?c.doorSide(st):ko&&!st.outside?c.layoutSign(st.d):-c.doorSide(st)
  // Enamel boards at Gangnam and the window-mounted Namwirye station 821.jpg.
  const enamel=(p:Ctx,before:Stop|undefined,after:Stop|undefined)=>{
    p.fillStyle='#fbfaf6';p.fillRect(0,0,960,512)
    p.strokeStyle=line.color;p.lineWidth=17;p.strokeRect(14,14,932,484)
    disc(p,line,332,87,51,code)
    text(p,st.stop.name.split('').join(namwirye?' ':'  '),namwirye?554:509,90,92,ink,namwirye?305:210)
    text(p,st.stop.en,480,168,46,ink,370)
    text(p,namwirye?namwiryeReading:readings[st.stop.name],480,219,35,ink,380)
    p.strokeStyle=ink;p.lineWidth=7;p.setLineDash([7,9])
    p.beginPath();p.moveTo(100,274);p.lineTo(860,274);p.stroke();p.setLineDash([])
    p.fillStyle='#fbfaf6';p.beginPath();p.arc(480,274,14,0,2*Math.PI);p.fill();p.stroke()
    arrow(p,480+direction*380,274,direction<0?Math.PI:0,28,ink)
    for(const [stop,x] of [[before,480-direction*227],[after,480+direction*227]] as const){
      if(!stop)continue
      if(namwirye)disc(p,line,x,274,27,stop.code)
      const color=stop===after?ink:'#777a77'
      text(p,stop.name.split('').join('  '),x,348,64,color,343)
      text(p,stop.en,x,412,32,color,404)
      text(p,readings[stop.name]??'',x,454,25,color,358)
    }
  }
  const ink='#181a1c'
  // Suspended navy sign at Yeoju (Yeoju_stn_1.jpg) and the boarding
  // direction signs at Samdong (Samdong_stn_3.jpg).
  const yeoju=kh&&code==='K420'
  const endBoard=(p:Ctx,before?:Stop,after?:Stop)=>{
    const side=after?direction:-direction
    const col='#f9f9f4'
    p.fillStyle='#153464';p.fillRect(0,0,1536,320)
    p.fillStyle='#ffcd28';p.fillRect(49,261,1438,21)
    p.fillRect(side>0?1467:49,261,20,49)
    disc(p,line,529,78,60,code)
    text(p,'여 주',801,58,97,col,363)
    text(p,'(여주대)',801,135,62,col,382)
    text(p,'Yeoju',801,189,46,col,405)
    text(p,readings['여주']??'',801,231,32,col,413)
    const stop=before??after
    if(stop){
      const x=768+side*525
      text(p,stop.name,x,164,51,col,326)
      text(p,stop.en,x,220,34,col,371)
    }
  }
  const nine=!st.outside&&(line.code==='K9'||line.code==='K9X')?nineSigns(c,st,net.K9?.stops??line.stops,links,make):undefined
  const name=nine?.name??make('name',square?960:1536,square?512:320,(p,w,h)=>{
    const s=st.stop,side=direction
    if(yeoju)return endBoard(p,prev,next)
    if(square)return enamel(p,prev,next)
    if(ko)return ko.board(p,side,prev,next)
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
  // On the other track both the traveller and the board normal reverse.
  // Keep the stations in geographical order, with the arrow at the new head.
  const opposite=nine?.opposite??(ko?make('reverse',square?960:1536,square?512:320,p=>yeoju?endBoard(p,next,prev):square?enamel(p,next,prev):ko.board(p,direction,next,prev)):name)
  const nameFor=(other:boolean)=>other?opposite:name
  const pole=nine?.pole??make('column',ko?384:256,ko?512:1024,(p,w,h)=>{
    if(ko)return ko.pillar(p)
    p.fillStyle=dark;p.fillRect(0,0,w,h)
    p.fillStyle=line.color;p.fillRect(0,0,w,34)
    disc(p,line,w/2,151,89,code)
    const size=Math.min(102,595/st.stop.name.length)
    ;[...st.stop.name].forEach((char,i)=>text(p,char,w/2,548+(i-(st.stop.name.length-1)/2)*size,size*.94,'#fff',183))
    text(p,st.stop.en,w/2,920,27,'#fff',232,'center',510,true)
    p.fillStyle=line.color;p.fillRect(0,989,w,35)
  },.71)
  const platform=nine?.platform??make('platform',1280,256,(p,w,h)=>{
    p.fillStyle=dark;p.fillRect(0,0,w,h)
    if(ko)return ko.platform(p,number,next,last,c.dir)
    p.fillStyle=line.color;p.fillRect(0,211,w,45);p.fillRect(0,0,174,h)
    text(p,number,87,120,184,'#121c26',150,'center',780,true)
    disc(p,line,279,107,75,line.code)
    text(p,(next?.name??last.name)+(next&&next.name!==last.name?'・'+last.name:'')+' 方面',386,69,62,'#fff',842,'left')
    text(p,'For '+(next?.en&&next.name!==last.name?next.en+' & ':'')+last.en,389,156,36,'#d7e4f6',842,'left',490,true)
    text(p,route.name,202,232,29,dark,427,'left',750)
    text(p,route.en,w-25,233,27,dark,544,'right',690,true)
  },1.23)
  const exit=nine?.exit??make('exit',1024,256,(p,w,h)=>{
    if(ko)return ko.exit(p)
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
      const options=transfers(item.stop)
      options.slice(0,3).forEach((l,k)=>disc(p,l,x,392+k*43,20,l.code))
    })
  },.79)
  const board=korean?new StationBoard(c,st,korail):undefined
  const led=make('led',korean?1280:1024,korean?360:256,(p,w,h)=>{
    if(board)return board.paint(p)
    p.fillStyle='#060b0b';p.fillRect(0,0,w,h)
    const express=line.code==='K9X'||times&&c.stations.some((s,i,list)=>!times[s.i]&&i>0&&times[list[i-1].i]&&i<list.findLastIndex(t=>times[t.i]))
    text(p,'先発',22,62,56,'#de8131',143,'left')
    text(p,'各駅停車',205,62,57,express?'#ff6335':'#50e298',271,'left')
    text(p,last.name,750,62,61,'#f99730',503)
    text(p,express?'Express':'Local',208,168,47,'#73d898',266,'left',570,true)
    text(p,last.en,753,167,49,'#de8131',497,'center',580,true)
    for(let i=0;i<h;i+=5){p.fillStyle='#0008';p.fillRect(0,i,w,1.4)}
    for(let i=0;i<w;i+=5){p.fillStyle='#0006';p.fillRect(i,0,1,h)}
  },korean?1.05:1.8)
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
  // Door-head panels face passengers on the platform, opposite to a
  // suspended name board seen from the train.
  const toward=c.doorSide(st)
  const railHeader=(id:string,before?:Stop,after?:Stop)=>make(id,1024,172,(p,w,h)=>{
    p.fillStyle='#e8e8df';p.fillRect(0,0,w,h)
    disc(p,line,334,77,36,code)
    text(p,st.stop.name,532,64,62,ink,277)
    text(p,st.stop.en,532,119,31,ink,285)
    for(const [o,stop] of [[-toward,before],[toward,after]] as const){
      if(!stop)continue
      const x=512+o*380
      text(p,stop.name,x,67,38,ink,200)
      text(p,stop.en,x,110,24,ink,219)
      if(stop===after)arrow(p,x+o*102,67,o>0?0:Math.PI,16,ink)
    }
  })
  const doorHeader=(id:string,before?:Stop,after?:Stop)=>kh?railHeader(id,before,after):
    ko?make(id,768,128,p=>ko.header(p,toward,before,after)):undefined
  const header=nine?.header??doorHeader('header',prev,next)
  const farHeader=nine?.farHeader??(kh||ko?.directional?doorHeader('farHeader',next,prev):header)
  const gangnamGuide=gangnam&&ko?make('gangnamGuide',1280,256,p=>ko.gangnamGuide(p,c.dir,toward)):undefined
  const wayfinding=kh&&st.outside?[0,1,2,3].map(i=>make('direction'+i,1024,192,(p,w,h)=>{
    const side=i%2?1:-1,up=yeoju||(i<2?c.dir:-c.dir)<0
    const east=Number(code.slice(1))>=418
    const toward=up?['판교 이매','Pangyo   Imae']:east?['여주','Yeoju']:['부발 여주','Bubal   Yeoju']
    const x=512-side*86
    p.fillStyle='#124a85';p.fillRect(0,0,w,h)
    arrow(p,512+side*414,96,side>0?0:Math.PI,61,ivory)
    p.strokeStyle=ivory;p.lineWidth=5;p.beginPath();p.arc(x-305,92,63,0,2*Math.PI);p.stroke()
    text(p,'경강',x-305,94,45,ivory,103)
    text(p,toward[0],x+66,66,80,ivory,560)
    text(p,toward[1],x+66,148,37,ivory,560)
  })):[]
  const gaehwa=line.code==='K9'&&code==='901'
  const noryangjin=code==='136'&&!!c.track.han
  // Noryangjin-ro entrance 2 has a narrow navy entrance strip.
  // The larger station name is on the light grey lift shaft beside it.
  const liftName=noryangjin?make('lift-name',768,272,p=>{
    p.shadowColor='#243138';p.shadowBlur=12;p.shadowOffsetY=5
    text(p,'노량진역',384,99,146,ivory,667)
    p.fillStyle=ivory;p.fillRect(43,172,682,5)
    text(p,'Noryangjin Station  鷺梁津驛',384,222,49,ivory,675)
  }):undefined
  const exterior=gaehwa?make('exterior',1280,256,(p,w,h)=>{
    p.fillStyle='#252b30';p.fillRect(0,0,w,h)
    disc(p,line,w*.135,h/2,91,'9')
    text(p,'개화역',521,127,159,ivory,447)
    text(p,'Gaehwa',997,138,95,ivory,397,'center',550,true)
  }):noryangjin?make('exterior',1280,168,(p,w,h)=>{
    p.fillStyle='#102e57';p.fillRect(0,0,w,h)
    p.strokeStyle=ivory;p.lineWidth=4;p.beginPath();p.arc(97,84,59,0,2*Math.PI);p.stroke()
    text(p,code,97,66,35,ivory,89)
    text(p,'1호선',97,106,27,ivory,84)
    text(p,st.stop.name,486,86,93,ivory,286)
    text(p,st.stop.en,659,59,44,ivory,257,'left',650,true)
    text(p,readings[st.stop.name],659,113,31,ivory,257,'left')
    text(p,'출입구',1100,63,31,ivory,115)
    text(p,'Entrance',1100,107,26,ivory,118,'center',600,true)
    text(p,'2',1209,84,96,ivory,78)
  }):ko&&line.code==='Kh'&&st.outside?make('exterior',1280,256,ko.stationFace):name
  const warning=gaehwa?make('warning',512,152,p=>{
    p.fillStyle='#20222c';p.beginPath();p.roundRect(0,0,512,152,76);p.fill()
    p.fillStyle='#ffe174';p.fill(new Path2D('M30 112L85 29L140 112Z'))
    text(p,'!',85,87,62,'#24272c',34)
    text(p,'발빠짐 주의!',319,59,58,'#ffdf73',316)
    text(p,'Mind the gap',314,111,29,ivory,299,'center',550,true)
  }):undefined
  const ads=ko?[0,1,2,3].map(i=>make('poster'+i,512,512,p=>poster(p,i),.9)):[]
  const towerAd=gangnam?make('tower',512,864,p=>{
    poster(p,0)
    p.fillStyle='#04345d';p.fillRect(0,512,512,352)
    text(p,'서울에서 만나는',256,597,49,'#daeff9',445)
    text(p,'서해의 하루',256,691,74,'#fcfcf6',462)
    text(p,'오이도역  4호선 · 수인분당선',256,811,32,'#c4e9f1',460)
  },1.17):undefined
  const updateBoard=(sim:import('../simulation.ts').Simulation)=>board?.update(sim,kit,led)
  const mall=st.stop.name==='용산'?make('mall',768,320,(p,w,h)=>{
    p.fillStyle='#333843';p.fillRect(0,0,w,h)
    text(p,'IPARK',w/2,119,177,ivory,w*.87,'center',650,true)
    text(p,'M A L L',w/2,251,63,ivory,w*.72,'center',540,true)
  }):undefined
  const store=mall?make('store',512,196,(p,w,h)=>{
    p.fillStyle='#eaa42d';p.fillRect(0,0,w,h)
    text(p,'emart',w/2,h/2,157,'#3a3a35',w*.96,'center',800,true)
  }):undefined
  return {...nine,name,nameFor,exterior,liftName,warning,store,ads,towerAd,gangnamGuide,updateBoard,pole,platform,exit,map,led,stop,car,operator,mall,header,farHeader,wayfinding,korail,refreshLanguage,dispose:()=>kit.remove(keys)}
}
