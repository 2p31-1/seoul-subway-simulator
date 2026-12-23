import {doorFinish,secondPhase} from './platform-finish.ts'
import {hubBoard,paintHubBoard} from './stations/line34-boards.ts'
import {geumjeongSigns} from './geumjeong-signs.ts'
import {FarBoard,StationBoard} from './board.ts'
import {platformCharts} from './stations/platform-charts.ts'
import {belowConcourse} from './platform-access.ts'
import {stopDisplay,stopGuideState,stopPlate} from './stop-guide.ts'
import {gateBox,gateNotice,network,nineSigns,verse} from './nine-signs.ts'
import {airportDiagram,columnPlaque,stationPlaque} from './station-plaques.ts'
import {FrontSide} from 'three'
import {discs,isKorail,koreanSigns,kyFaces,plainFace,pylons,suinGates,namwiryeReading,poster,signOperator,stationFont} from './koreanSigns.ts'
import type {Course,Platform} from '../course.ts'
import {type Network,isToei,type Line,type Stop,mainCode} from '../lines.ts'
import {canvasMap,font,latin,type Surfaces} from './materials.ts'
import {displayLine,drawMark,drawOperator} from '../identity.ts'
import {signText} from '../seoul/ko.ts'
import {stationHouse} from './stations/houses.ts'
import {readings} from './signReadings.ts'
import {line1Boards,nameBlades,roofNames,type Board} from '../seoul/line1-boards.ts'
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
  const agency=signOperator(line,code,st.outside)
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
  const ko=korean?koreanSigns(line,st,links,belowConcourse(st)):undefined
  const plaque=korean?stationPlaque(line,st,c.dir):undefined
  const column=korean?columnPlaque(line,st):undefined
  const kh=line.code==='Kh'
  const gangnam=line.code==='K2'&&code==='222'
  const namwirye=line.code==='K8'&&code==='821'
  const square=namwirye
  const cityHall=line.code==='K2'&&code==='201'
  const dangsan=line.code==='K2'&&code==='237'
  const jayang=line.code==='K7'&&code==='728'
  const house=stationHouse(line.code,code)
  const oksu3=line.code==='K3'&&code==='335'
  const oksuRail=line.code==='Kc'&&code==='K114'
  const arexShed=line.code==='Ke'&&['A06','A07','A071','A072','A08'].includes(code)
  // Line 9 prints the names straight on the grey head of the screen doors.
  const nineHead=!st.outside&&/^K9X?$/.test(line.code),mapped=nineHead||line.code==='Km'
  const arexLine=line.code==='Ke',plainHead=mapped||arexLine&&!st.outside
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
        if(plainHead&&/header$/i.test(id)||ko?.flush&&/^(header|farHeader)/.test(id)){material.transparent=true;material.depthWrite=false}
        if(id==='roof-name'&&(code==='115'||code==='P171'||code==='P174'))material.alphaTest=.48
        if(id==='warning'||id==='caution'||id==='verse'||id==='screen'||id==='farScreen'||id.startsWith('disc-')||id==='lift-name'||id==='arrival-sticker'||id==='stop'&&code==='P144-1'||(jayang||house||arexShed||line.code==='Kp'||line.code==='Kk'||line.code==='Kd'&&plainFace.has(code)||line.code==='Kh'&&kyFaces.has(code))&&id==='exterior'
          ||(dangsan||oksu3||line.code==='Kp'||ko?.unseo||plaque&&plaque.edge==null)&&/^(name|reverse)/.test(id))material.alphaTest=.48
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
  // The islands of Incheon Line 1 and the Seohae Line carry their boards on
  // the platform itself, where the passenger looks away from the train.
  const isle=!st.outside&&st.side>0&&['Ka','Ki'].includes(line.code)
  const direction=isle?-c.doorSide(st):code==='A05'&&line.code==='Ke'?c.doorSide(st):ko&&!st.outside?c.layoutSign(st.d):-c.doorSide(st)
  // The window-mounted enamel board of Namwirye station 821.jpg.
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
  const ink='#181a1c',white='#fffefa',yellow='#ffcc21'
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
  // Dangsan, Line 2. Window and wayfinding boards seen on the inner circle.
  // The opposite side is inferred. The park is always at the Hapjeong end.
  function badge(p:Ctx,x:number,y:number,r:number,color:string){
    p.fillStyle=color;p.beginPath();p.arc(x,y,r,0,2*Math.PI);p.fill()
  }
  function dangsanName(p:Ctx,before?:Stop,after?:Stop){
    const green='#14613d'
    p.fillStyle='#b3b1a5';p.fillRect(0,73,2048,96)
    p.fillStyle=green;p.fillRect(0,79,2048,84)
    p.beginPath();p.roundRect(677,0,694,242,121);p.fill()
    p.fillStyle=white;p.beginPath();p.roundRect(699,22,650,198,99);p.fill()
    badge(p,772,121,56,green)
    text(p,code,772,121,37,white,97)
    text(p,'당 산',1035,76,65,ink,298)
    text(p,'Dangsan',1035,139,34,ink,254)
    text(p,readings['당산'],1035,182,26,ink,330)
    arrow(p,638,121,Math.PI,21,white)
    for(const [station,x] of [[after,96],[before,1416]] as const){
      if(!station)continue
      badge(p,x,121,25,white)
      text(p,station.code,x,121,17,green,43)
      text(p,station.name,x+144,121,39,white,212)
      text(p,station.en,x+379,103,22,white,235)
      text(p,readings[station.name]??'',x+379,137,18,white,235)
    }
  }
  function dangsanGuide(p:Ctx,dir:number){
    p.fillStyle=white;p.fillRect(0,0,1792,176)
    badge(p,79,88,64,'#187443')
    text(p,'2',79,88,95,white,100)
    text(p,dir>0?'합정 · 시청 · 왕십리 · 건대입구':'영등포구청 · 신도림 · 사당 · 선릉',530,61,53,ink,720)
    text(p,dir>0?'Hapjeong     City Hall     Wangsimni     Konkuk Univ.':'Yeongdeungpo-gu Office     Sindorim     Sadang     Seolleung',530,123,29,ink,720)
    p.fillStyle=yellow;p.fillRect(914,0,373,176)
    text(p,'나가는 곳',1101,59,59,ink,300)
    text(p,'Exit       出口',1101,126,35,ink,272)
    for(let i=0;i<6;i++){
      const x=1330+48*i
      badge(p,x,53,22,ink);badge(p,x,53,20,white)
      text(p,String(i+1),x,53,30,ink,34)
    }
    text(p,'⑦~⑬ 번 출구',1450,118,36,ink,291)
    arrow(p,1696,88,-Math.PI/2,65,ink)
  }
  function park(p:Ctx,dir:number){
    p.fillStyle=yellow;p.fillRect(0,0,384,576)
    arrow(p,dir>0?63:321,44,dir>0?Math.PI:0,31,ink)
    const center=dir>0?231:153
    text(p,'한강공원방면',center,27,35,ink,258)
    text(p,'To Hangang Park',center,65,25,ink,257)
    // Schematic only. The bridge crosses the riverside highway northwest of exit 4.
    p.fillStyle='#ece9df';p.fillRect(0,90,384,390)
    p.fillStyle='#bcdac3';p.fill(new Path2D('M0 90H183L0 305Z'))
    p.fillStyle='#91bcdc';p.fill(new Path2D('M0 90H119L0 198Z'))
    p.fillStyle='#bcbabb';p.fill(new Path2D('M0 351L226 90H267L0 408Z M68 480L384 119V146L94 480Z M384 398L0 144V151L384 406Z'))
    p.fillStyle='#686972';p.fill(new Path2D('M86 195L367 383L360 394L78 206Z'))
    p.fillStyle='#296746';p.fill(new Path2D('M197 258L298 326L280 353L179 285Z'))
    text(p,'한강공원',111,149,21,ink,114)
    text(p,'당산역',209,354,21,ink,80)
    for(const [i,[x,y]] of [[276,388],[246,369],[189,307],[216,252],[278,293],[309,314]].entries()){
      badge(p,x,y,14,yellow)
      text(p,String(i+1),x,y,19,ink,23)
    }
    text(p,'한강공원 연결 보행로',192,509,25,ink,344)
    text(p,'4번 출구 방면',192,548,24,ink,344)
  }
  const nine=!st.outside&&(line.code==='K9'||line.code==='K9X')?nineSigns(c,st,net.K9?.stops??line.stops,links,make):undefined
  const boardWidth=dangsan?2048:plaque?.px??(square?960:oksuRail?920:1536)
  const boardHeight=dangsan?242:plaque?.py??(square?512:oksu3?256:320)
  function paintKorean(p:Ctx,before?:Stop,after?:Stop,direction_=direction){
    if(dangsan)return dangsanName(p,before,after)
    if(plaque)return plaque.paint(p,direction_,before,after)
    if(yeoju)return endBoard(p,before,after)
    if(square)return enamel(p,before,after)
    ko?.board(p,direction_,before,after)
  }
  const name=nine?.name??make('name',boardWidth,boardHeight,(p,w,h)=>{
    const s=st.stop,side=direction
    if(ko)return paintKorean(p,prev,next)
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
  const opposite=nine?.opposite??(ko?make('reverse',boardWidth,boardHeight,p=>paintKorean(p,next,prev)):name)
  // Both faces of a paired island serve one direction, so the arrow turns
  // over on the face towards the middle.
  // So do the two edges of an island between a main and a refuge track on the
  // Gyeongui-Jungang and Gyeongchun lines (353).
  const refuge=/^K[cf]/.test(line.code)&&!!st.outside&&(st.siding==='inner'||line.code==='Kc'&&code==='K120')
  const paired=isle&&(st.siding==='outer'||st.siding==='middle')||refuge
  const inward=paired?[make('name-inner',boardWidth,boardHeight,p=>paintKorean(p,prev,next,-direction)),
    make('reverse-inner',boardWidth,boardHeight,p=>paintKorean(p,next,prev,-direction))]:undefined
  const nameFor=(other:boolean,inner=false)=>inner&&inward?inward[+other]:other?opposite:name
  const colWidth=column?.px??(oksuRail?288:ko&&!oksu3?384:256)
  const colHeight=column?.py??(ko&&!oksuRail?512:1024)
  const colDirection=column||cityHall?-c.doorSide(st):direction
  const pole=nine?.pole??make('column',colWidth,colHeight,(p,w,h)=>{
    if(column)return column.paint(p,colDirection,prev,next)
    if(ko)return ko.pillar(p,colDirection,prev,next)
    p.fillStyle=dark;p.fillRect(0,0,w,h)
    p.fillStyle=line.color;p.fillRect(0,0,w,34)
    disc(p,line,w/2,151,89,code)
    const size=Math.min(102,595/st.stop.name.length)
    ;[...st.stop.name].forEach((char,i)=>text(p,char,w/2,548+(i-(st.stop.name.length-1)/2)*size,size*.94,'#fff',183))
    text(p,st.stop.en,w/2,920,27,'#fff',232,'center',510,true)
    p.fillStyle=line.color;p.fillRect(0,989,w,35)
  },.71)
  const farPole=(jayang||cityHall||column)&&ko?make('column-back',colWidth,colHeight,p=>
    column?column.paint(p,colDirection,next,prev):ko.pillar(p,colDirection,next,prev),.71):pole
  const upright=ko&&st.outside&&/^K[cf]/.test(line.code)&&code!=='K114'?make('upright',256,848,p=>ko.upright(p),.71):undefined
  // Line 1 on the surface. Index 0 points left and 1 right, as seen by the reader.
  const boards=ko&&korail&&st.outside&&line.code.startsWith('K1')?line1Boards(code,c.dir,st.platform):undefined
  const pair=(id:string,board?:Board)=>ko&&boards&&board?[-1,1].map(to=>make('guide-'+id+to,1024,208,p=>ko.guide(p,boards.look,board,to),1.23)):undefined
  const guide=boards&&ko?{joined:boards.look.joined,near:pair('near',boards.near)!,far:pair('far',boards.far),
    opposite:st.layout==='island'&&st.siding!=='inner'?pair('opposite',boards.opposite):undefined}:undefined
  const roofName=ko&&boards&&roofNames.has(code)?make('roof-name',768,288,p=>ko.roofName(p)):undefined
  const line1Entrance=ko&&boards?make('entrance',1200,140,p=>ko.line1Entrance(p)):undefined
  const platform=dangsan?make('platform',1792,176,p=>dangsanGuide(p,c.dir),1.23):nine?.platform??make('platform',1280,256,(p,w,h)=>{
    p.fillStyle=dark;p.fillRect(0,0,w,h)
    if(ko&&boards){p.scale(1.25,256/208);return ko.guide(p,boards.look,boards.near,0)}
    if(ko)return ko.platform(p,number,next,last,c.dir)
    p.fillStyle=line.color;p.fillRect(0,211,w,45);p.fillRect(0,0,174,h)
    text(p,number,87,120,184,'#121c26',150,'center',780,true)
    disc(p,line,279,107,75,line.code)
    text(p,(next?.name??last.name)+(next&&next.name!==last.name?'・'+last.name:'')+' 方面',386,69,62,'#fff',842,'left')
    text(p,'For '+(next?.en&&next.name!==last.name?next.en+' & ':'')+last.en,389,156,36,'#d7e4f6',842,'left',490,true)
    text(p,route.name,202,232,29,dark,427,'left',750)
    text(p,route.en,w-25,233,27,dark,544,'right',690,true)
  },1.23)
  // Lines whose fit-out hangs signs over the platform of the other track.
  const paired=/^K(d|g|h|k|oS?)$/.test(line.code)&&(!st.outside||line.code==='Kk')
  // Lines 3 and 4. Index 0 has the train on the left and 1 on the right, as seen by the reader.
  const hubPair=(id:string,dir:number,track:string)=>{
    const board=ko?hubBoard(line,code,dir,track):undefined
    return board&&[-1,1].map(to=>make('hub-'+id+to,1280,256,p=>paintHubBoard(p,board,to),1.23))
  }
  const near=hubPair('near',c.dir,number)
  const hubs=near&&{near,far:st.outside&&!oksu3?undefined:hubPair('far',-c.dir,number==='1'?'2':'1')}
  // The Ui-Sinseol board is mirrored on its other face, see koreanSigns.ts.
  const farPlatform=(line.code==='Kl'||line.code==='Kp')&&ko?make('platform-back',1280,256,p=>ko.platform(p,number,next,last,c.dir,true),1.23):dangsan?make('platform-back',1792,176,p=>dangsanGuide(p,-c.dir),1.23):(jayang||oksu3||oksuRail||isle||/^K[ai]$/.test(line.code)||paired)&&ko?make('platform-back',1280,256,p=>
    ko.platform(p,number==='1'?'2':'1',prev,c.stations[0].stop,-c.dir),1.23):nine?.farPlatform
  // The other platform of the maglev names the other end of the line.
  const [backPlatform,farBackPlatform]=line.code==='Kp'&&ko&&st.stop.code!=='101'?[false,true].map(far=>
    make(far?'platform-far-back':'platform-other',1280,256,p=>ko.platform(p,number,prev,c.stations[0].stop,-c.dir,far),1.23)):[]
  const hangang=dangsan?make('hangang',384,576,p=>park(p,c.dir)):undefined
  const farHangang=dangsan?make('hangang-back',384,576,p=>park(p,-c.dir)):undefined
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
  const farExit=jayang&&ko?make('exit-park',1024,256,p=>ko.exit(p,true),1.18):exit
  // Oksu, KRIC theme essay 4099, photos 105, 114, 120 and 124. These
  // belong to the individual concourses rather than the whole network.
  const waiting=oksu3?make('waiting',1280,160,(p,w,h)=>{
    p.fillStyle='#3d53af';p.fillRect(0,0,w,h)
    p.fillStyle=white;p.beginPath();p.roundRect(290,44,69,69,9);p.fill()
    p.fillStyle='#3d53af';p.beginPath();p.arc(311,62,8,0,Math.PI*2);p.fill()
    p.fill(new Path2D('M303 73H319V84H339L346 102H335L329 92H303Z M295 69H299V97H322V103H295Z'))
    text(p,'고객 대기실',550,79,72,white,344)
    text(p,'Waiting Room',873,91,42,white,286,'center',500)
  }):undefined
  const daiso=oksu3||oksuRail?make('daiso',1280,224,(p,w,h)=>{
    const red='#ce151f'
    p.fillStyle=white;p.fillRect(0,0,w,h)
    p.fillStyle=red;p.beginPath();p.roundRect(45,30,172,166,11);p.fill()
    p.strokeStyle=white;p.lineWidth=7
    for(let i=0;i<6;i++){
      p.beginPath();p.arc(82+i%3*49,63+Math.floor(i/3)*46,12,0,Math.PI*2);p.stroke()
    }
    text(p,'daiso',131,158,43,white,138,'center',700,true)
    text(p,'다이소',523,111,146,red,534,'center',900)
    p.fillStyle='#212532';p.fillRect(849,0,431,h)
    text(p,'다이소',983,66,61,white,218)
    text(p,'매장입구',983,151,55,white,221)
    for(const x of [1150,1218])arrow(p,x,113,0,44,yellow)
  }):undefined
  const office=oksuRail?make('station-office',960,240,(p,w,h)=>{
    const navy='#18223c'
    p.fillStyle='#f5f5fa';p.fillRect(0,0,w,h)
    p.fillStyle=navy;p.beginPath();p.roundRect(45,38,155,159,18);p.fill()
    p.fillStyle=white;p.beginPath();p.arc(122,98,21,0,Math.PI*2);p.fill()
    p.fill(new Path2D('M91 64L152 68L145 83H99Z M90 172V133L109 124H134L154 133V172H139V144H135V178H109V144H105V172Z'))
    text(p,'역무실',398,88,83,navy,278)
    text(p,'Station Room',418,176,47,navy,311,'center',500)
    text(p,'车站服务中心  駅務室',756,179,34,navy,323,'center',500)
  }):undefined
  const yongsanTransfer=oksuRail?make('transfer-notice',480,736,(p,w,h)=>{
    p.fillStyle='#0a3873';p.fillRect(0,0,w,h)
    text(p,'환 승 안 내',240,88,74,white,410)
    const red='#ff9181'
    text(p,'경부선',129,214,44,white,132)
    text(p,'천안, 수원,',297,214,44,red,183)
    text(p,'영등포 방면',117,284,44,red,199)
    text(p,'이나 경인선',338,284,44,white,218)
    text(p,'인천 방면',111,354,44,red,184)
    text(p,'으로 가실 분은',339,354,43,white,251)
    text(p,'용산역에서',240,445,63,'#ffe03d',344)
    text(p,'갈아타시기 바랍니다.',240,518,44,white,441)
    text(p,'옥 수 역 장',240,656,42,white,263)
  }):undefined
  const map=make('map',2048,512,(p,w,h)=>{
    if(line.code==='Ke')return airportDiagram(p,line.stops,code)
    // Second-phase boards are plain white enamel without a dark header.
    const plain=korean&&secondPhase(line.code,code),head=plain?ink:'#fff'
    p.fillStyle='#eef1ed';p.fillRect(0,0,w,h)
    if(!plain){p.fillStyle=dark;p.fillRect(0,0,w,88)}
    disc(p,line,63,44,36,line.code)
    text(p,route.name,116,42,43,head,430,'left')
    if(korean){
      p.fillStyle='#c04834';p.beginPath();p.roundRect(534,21,119,47,6);p.fill()
      text(p,'현재역',594,45,29,white,97)
      text(p,st.stop.name,674,45,38,plain?ink:white,194,'left')
    }else drawOperator(p,line.code,w/2-146,44,34)
    text(p,agency.ko,w/2+34,42,35,plain?ink:'#f4f7f5',284,'center',700)
    text(p,route.en,w-39,46,33,head,552,'right',600,true)
    const order=c.doorSide(st)===1?[...c.stations].reverse():c.stations
    const delta=(w-125)/Math.max(1,order.length-1)
    // Preserve station codes such as D07 and S01. They are not Tokyo
    // line initials, even though they share a letter and two digits.
    function stationCode(value:string,x:number,y:number,r:number){
      if(!korean)return disc(p,line,x,y,r,value)
      p.fillStyle=line.color;p.beginPath();p.arc(x,y,r,0,2*Math.PI);p.fill()
      p.lineWidth=Math.max(1.5,r*.09);p.strokeStyle=white;p.stroke()
      text(p,value,x,y+1,r*.88,white,1.7*r)
    }
    if(korean&&(loop||order.length>46)){
      // A single strip leaves less than 25 pixels for each of the 80
      // addresses on the Sinchang service. Fold without cutting the line.
      // Rotate Line 2 back to City Hall even when the trip began elsewhere.
      const sequence=loop?order.slice(0,-1):order
      const first=loop?Math.max(0,sequence.findIndex(item=>item.stop.code==='201')):0
      const stops=first?sequence.slice(first).concat(sequence.slice(0,first)):sequence
      const count=Math.ceil(stops.length/2),start=loop?148:63,end=1900
      p.strokeStyle=line.color;p.lineWidth=16
      p.beginPath();p.moveTo(start,221);p.lineTo(end,221)
      p.bezierCurveTo(2048,221,2048,441,end,441);p.lineTo(start,441)
      if(loop)p.bezierCurveTo(0,441,0,221,start,221)
      p.stroke()
      for(const [row,items] of [stops.slice(0,count),stops.slice(count)].entries()){
        const pitch=(end-start)/(items.length-1),y=221+row*220
        items.forEach((item,i)=>{
          const x=row?end-i*pitch:start+i*pitch,r=Math.min(22,pitch*.445)
          const hot=loop?item.stop.code===code:item.index===st.index,stop=item.stop,size=Math.min(27,88/stop.name.length)
          if(hot){
            p.fillStyle='#d94128';p.beginPath();p.arc(x,y,r+5,0,2*Math.PI);p.fill()
          }
          ;[...stop.name].forEach((a,j)=>text(p,a,x,y-110+size*j,size,hot?'#b72718':ink,pitch-7))
          stationCode(stop.code,x,y,r)
          const links=transfers(stop)
          if(!links.length)return
          const cols=Math.min(links.length,Math.max(Math.ceil(links.length/2),Math.floor((pitch-4)/21)))
          const span=Math.min(cols===links.length?33:20,(pitch-3)/cols)
          links.forEach((l,j)=>{
            const n=j<cols?cols:links.length-cols
            const offset=cols===links.length?41:j<cols?34:54
            disc(p,l,x+(j%cols-(n-1)*.5)*span,y+offset,span*.47,l.code)
          })
        })
      }
      return
    }
    p.fillStyle=line.color;p.fillRect(62,320,w-125,24)
    order.forEach((item,i)=>{
      const x=i*delta+62
      const hot=item.index===st.index
      if(hot){
        p.fillStyle='#e54929';p.beginPath();p.moveTo(x,292);p.lineTo(x-21,268);p.lineTo(x+21,268);p.fill()
      }
      const size=Math.min(31,143/item.stop.name.length)
      ;[...item.stop.name].forEach((a,k)=>text(p,a,x,138+k*size,size,hot?'#b72718':'#101923',delta-4))
      stationCode(item.stop.code,x,331,Math.min(34,delta*.4))
      const options=transfers(item.stop)
      const count=korean?options.length:Math.min(3,options.length)
      const step=korean?Math.min(43,132/Math.max(1,count),delta*.95):43
      options.slice(0,count).forEach((l,k)=>disc(p,l,x,392+k*step,korean?Math.min(20,step*.46):20,l.code))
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
  const farBoard=paired?new FarBoard(c,st,korail):undefined
  const farLed=farBoard?make('led-back',1280,360,p=>farBoard.paint(p),1.05):undefined
  const stopBoard=(p:Ctx,w:number,h:number)=>{
    if(korean)return stopPlate(p,w,h,st.stop.name,line.train.count,code==='P144-1',korail)
    p.fillStyle='#f4f4e9';p.fillRect(0,0,w,h)
    p.fillStyle='#18202c';p.fillRect(5,5,246,246)
    if(isEnglish()){
      text(p,'停',128,74,119,'#f2f1e9',213)
      text(p,'STOP',128,169,70,'#f2f1e9',215,'center',800,true)
    }else text(p,'停',128,112,166,'#f2f1e9',213)
    p.fillStyle=line.color;p.fillRect(0,214,256,42)
  }
  const stop=make('stop',256,korean&&code!=='P144-1'?320:256,stopBoard,.74)
  const indicator=korean&&code!=='P144-1'&&st.siding!=='bypass'?make('stop-guide',320,248,stopDisplay,1.3):undefined
  const flashError=korail&&/^K[134]/.test(line.code)
  const bar=line.code.startsWith('K1')&&code==='135'&&c.dir<0
  let guideKey=''
  const updateGuide=(position:number,open:number,elapsed:number)=>{
    if(!indicator||times&&!times[st.i])return
    const state=stopGuideState(position-st.d,open,elapsed,flashError,st.half+c.halfTrain)
    const key=state?state.word+state.distance+state.red+state.dim:''
    if(key===guideKey||!kit.has(indicator))return
    const texture=kit.material(indicator).map!,canvas=texture.image as HTMLCanvasElement
    stopDisplay(canvas.getContext('2d')!,canvas.width,canvas.height,state,bar)
    texture.needsUpdate=true
    guideKey=key
  }
  const refreshLanguage=()=>{
    // Queued signs pick up the current language when first painted.
    if(!kit.has(stop))return
    const texture=kit.material(stop).map!
    const canvas=texture.image as HTMLCanvasElement
    stopBoard(canvas.getContext('2d')!,canvas.width,canvas.height)
    texture.needsUpdate=true
  }
  // Seoul City's 2023 pilot at City Hall uses separate decals bonded to the glass.
  const cityGlass=cityHall?{
    name:make('arrival-sticker',512,196,p=>{
      p.fillStyle='#ecf3f4';p.beginPath();p.roundRect(1,1,510,194,97);p.fill()
      p.strokeStyle='#149557';p.lineWidth=16;p.beginPath();p.roundRect(12,12,488,172,86);p.stroke()
      text(p,'시   청',256,76,84,ink,291)
      text(p,'City Hall',256,145,43,ink,263,'center',500)
    }),
    gap:make('platform-gap',512,302,p=>{
      p.fillStyle='#ffdc0c';p.fillRect(0,0,512,302)
      text(p,'MIND THE GAP',256,38,45,ink,467,'center',850,true)
      text(p,'승강장 발빠짐 주의',256,94,57,ink,468)
      for(const x of [24,193,362]){
        p.fillStyle='#fffef6';p.fillRect(x,141,126,143)
        p.fillStyle='#646768';p.fillRect(x+3,228,69,31)
        p.fillStyle='#db9136';p.fillRect(x+3,223,69,9)
        p.fillStyle='#818a8f';p.fillRect(x+96,153,27,122)
        p.fillStyle='#e54329';p.beginPath();p.moveTo(x+48,189);p.lineTo(x+94,189)
        p.lineTo(x+82,221);p.fill()
        text(p,'!',x+75,174,35,'#d22713',44)
      }
    })
  }:undefined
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
    text(p,agency.ko,393,63,63,dark,403,'center',760)
    text(p,agency.en,393,128,32,dark,404,'center',580,true)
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
  const doorHeader=(id:string,before?:Stop,after?:Stop,side=toward)=>kh?railHeader(id,before,after):
    ko?make(id,768,128,p=>ko.header(p,side,before,after)):undefined
  const header=nine?.header??doorHeader('header',prev,next)
  const headMap=line.code.startsWith('Kj')&&/^U/.test(code)?make('head-map',1024,150,(p,w,h)=>{
    // Line diagram over the doors: white above, amber below.
    p.fillStyle='#f3f3ef';p.fillRect(0,0,w,h)
    p.fillStyle='#d9862b';p.fillRect(0,108,w,42)
    text(p,'U Line 의정부경전철',150,130,22,'#fff',270)
    const stops=toward>0?[...line.stops].reverse():line.stops,step=(w-110)/Math.max(1,stops.length-1)
    p.fillStyle='#b9b9b4';p.fillRect(55,69,w-110,6)
    stops.forEach((stop,i)=>{
      const x=55+i*step
      p.fillStyle=stop.code===code?'#d23c22':'#e59a35'
      p.beginPath();p.arc(x,72,stop.code===code?11:8,0,Math.PI*2);p.fill()
      text(p,stop.name,x,i%2?96:44,17,stop.code===code?'#b72718':ink,step*1.9)
    })
  }):undefined
  const farHeader=nine?.farHeader??(kh||dangsan||ko?.directional||line.code==='Kg'||line.code.startsWith('Ko')||(line.code==='Ka'||line.code==='Ki')&&!st.outside||line.code==='Kb'?doorHeader('farHeader',next,prev):header)
  // Behind the refuge track the arrow turns over, not the direction.
  const refugeHeaders=refuge?[doorHeader('header-refuge',prev,next,-toward as typeof toward),doorHeader('farHeader-refuge',next,prev,-toward as typeof toward)]:undefined
  const gangnamGuide=gangnam&&ko?make('gangnamGuide',1280,256,p=>ko.gangnamGuide(p,c.dir,toward)):undefined
  const transferDown=c.line.code==='K8'&&['811','820'].includes(code)&&ko?make('transferDown',1536,256,p=>ko.transferDown(p)):undefined
  const wayfinding=kh&&st.outside?[0,1,2,3].map(i=>make('direction'+i,1024,192,(p,w,h)=>{
    const side=i%2?1:-1,up=yeoju||(i<2?c.dir:-c.dir)<0
    // The nearest station is always next to the line badge and the arrow.
    const toward=(up?({K413:['삼동','이매','판교'],K416:['경기광주','판교'],K417:['경기광주','판교'],K418:['경기광주','판교'],K420:['부발','이매','판교']} as Record<string,string[]>)[code]??['이매','판교']:
      code==='K418'?['세종대왕릉','여주']:code==='K419'?['여주']:['부발','여주']).map(name=>c.line.stops.find(stop=>stop.name===name)!)
    if(side>0)toward.reverse()
    const badge=512+side*250,x=512-side*140
    p.fillStyle='#1b5cb0';p.fillRect(0,0,w,h)
    arrow(p,512+side*414,96,side>0?0:Math.PI,61,ivory)
    p.strokeStyle=ivory;p.lineWidth=4;p.beginPath();p.arc(badge,96,68,0,2*Math.PI);p.stroke()
    text(p,'경강선',badge,86,42,ivory,116)
    text(p,'Gyeonggang Line',badge,120,16,ivory,112)
    text(p,toward.map(stop=>stop.name).join('  '),x,70,76,ivory,560)
    text(p,toward.map(stop=>stop.en).join('    '),x,146,35,ivory,560)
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
  const exterior=dangsan?make('exterior',1120,160,p=>{
    p.fillStyle='#342f31';p.fillRect(0,0,1120,160)
    text(p,'당산',338,80,106,white,268)
    text(p,'Dangsan',707,89,68,white,398)
  }):gaehwa?make('exterior',1280,256,(p,w,h)=>{
    p.fillStyle='#252b30';p.fillRect(0,0,w,h)
    disc(p,line,w*.135,h/2,91,'9')
    text(p,'개화역',521,127,159,ivory,447)
    text(p,'Gaehwa',997,138,95,ivory,397,'center',550,true)
  }):namwirye?make('exterior',800,160,(p,w,h)=>{
    p.fillStyle='#e6e7e4';p.fillRect(0,0,w,h)
    text(p,'8호선 남위례역',w/2,84,116,'#34393b',770)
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
  }):ko&&(line.code==='Kh'||line.code==='Kk'||line.code==='Kp'||line.code==='Kd'&&(plainFace.has(st.stop.code)||['K265'].includes(st.stop.code))||jayang||house||arexShed)&&st.outside?make('exterior',1280,256,ko.stationFace):name
  const geumjeong=st.layout==='twin'&&((line.code==='K1S'||line.code==='K1D')&&code==='P149'||line.code==='K4'&&code==='443')
    ?geumjeongSigns(make):undefined
  // Red bracket sign on the two-tone post. DDU9cNd9Qlc, 1:57.
  const geumjeongSos=geumjeong?make('gj-sos',256,256,p=>{
    p.fillStyle='#ad2332';p.fillRect(0,0,256,256)
    text(p,'SOS',128,37,44,white,156)
    p.fill(new Path2D('M83 75L102 65L128 96L114 113Q125 134 148 143L164 128L195 151L184 172Q168 188 121 155Q80 124 77 89Z'))
    text(p,'비상통화',128,215,41,white,229)
  }):undefined
  // Commons: 20260730 2호선 당산역 승강장. Face the connecting passage.
  const dangsanTransfer=dangsan?make('transfer-nine',1224,160,p=>{
    p.fillStyle=white;p.fillRect(0,0,1224,160)
    arrow(p,73,80,-Math.PI/2,49,ink)
    badge(p,222,80,57,'#8b7448')
    text(p,'9',222,80,84,white,89)
    p.fillStyle='#8b7448';p.fillRect(297,0,328,160)
    text(p,'개화 · 김포공항',461,31,35,white,300)
    text(p,'Gaehwa     Gimpo Intl Airport',461,66,18,white,300)
    text(p,'여의도 · 중앙보훈병원',461,103,32,white,300)
    text(p,'Yeouido     VHS Medical Center',461,137,18,white,300)
    text(p,'갈아타는 곳',923,54,78,ink,532)
    text(p,'Transfer   换乘   乗り換え',923,124,35,ink,524)
  }):undefined
  const warning=gaehwa||dangsan||line.code==='K2'&&code==='212'||line.code==='K6'&&code==='648'?make('warning',512,152,p=>{
    p.fillStyle='#20222c';p.beginPath();p.roundRect(0,0,512,152,76);p.fill()
    p.fillStyle='#ffe174';p.fill(new Path2D('M30 112L85 29L140 112Z'))
    text(p,'!',85,87,62,'#24272c',34)
    text(p,'발빠짐 주의!',319,59,58,'#ffdf73',316)
    text(p,'Mind the gap',314,111,29,ivory,299,'center',550,true)
  }):undefined
  const networkMap=mapped?make('network',512,384,p=>network(p)):undefined
  const poem=nineHead&&(code==='904'||code==='928')?make('verse',256,384,p=>verse(p)):undefined
  const gateAd=nineHead&&/^9(04|08|18)$/.test(code)?[make('gate-ad',1024,820,gateNotice),make('gate-box',1024,200,gateBox,1.25)]:undefined
  // Notice on the screen doors: a grey pill on Lines 7 and 8, darker on Line 9
  // and the airport line (#5925, #735), bare letters on the glass of Lines 5 and 6.
  const caution=nineHead||arexLine||korean&&/^K(5M?|[678])$/.test(line.code)&&doorFinish(line.code,code)?.rim?make('caution',512,128,p=>{
    if(!/^K[56]/.test(line.code)){p.fillStyle=nineHead||arexLine?'#3f4447':'#777d80';p.beginPath();p.roundRect(0,0,512,128,62);p.fill()}
    p.fillStyle='#f3c33a';p.fill(new Path2D('M36 98L85 22L134 98Z'))
    text(p,'!',85,74,54,'#24272c',30)
    text(p,'발빠짐 주의!',312,48,54,'#f7cf55',310)
    text(p,'Watch your step',312,97,28,ivory,280,'center',550,true)
  }):undefined
  const ads=ko?[0,1,2,3].map(i=>make('poster'+i,512,512,p=>poster(p,i),.9)):[]
  const towerAd=gangnam?make('tower',512,864,p=>{
    poster(p,0)
    p.fillStyle='#04345d';p.fillRect(0,512,512,352)
    text(p,'서울에서 만나는',256,597,49,'#daeff9',445)
    text(p,'서해의 하루',256,691,74,'#fcfcf6',462)
    text(p,'오이도역  4호선 · 수인분당선',256,811,32,'#c4e9f1',460)
  },1.17):undefined
  const updateBoard=(sim:import('../simulation.ts').Simulation)=>{
    board?.update(sim,kit,led)
    if(farLed)farBoard!.update(sim,kit,farLed)
  }
  const mall=st.stop.name==='용산'?make('mall',768,320,(p,w,h)=>{
    p.fillStyle='#333843';p.fillRect(0,0,w,h)
    text(p,'IPARK',w/2,119,177,ivory,w*.87,'center',650,true)
    text(p,'M A L L',w/2,251,63,ivory,w*.72,'center',540,true)
  }):undefined
  const store=mall?make('store',512,196,(p,w,h)=>{
    p.fillStyle='#eaa42d';p.fillRect(0,0,w,h)
    text(p,'emart',w/2,h/2,157,'#3a3a35',w*.96,'center',800,true)
  }):undefined
  const kyeong=ko&&line.code==='Kh'&&kyFaces.has(st.stop.code)
  const suin=kyeong||ko&&line.code==='Kd'&&suinGates.has(st.stop.code)
  const entrance=ko&&line.code==='Kp'?make('entrance',1280,256,ko.entrance):suin?make('entrance',1280,160,ko.suinGate):exterior
  const pylon=suin&&(kyeong||pylons.has(st.stop.code))||ko&&/^K1[SDG]?$/.test(line.code)&&nameBlades.has(st.stop.code)?make('pylon',256,1080,ko.pylon):ko&&line.code==='Kk'&&st.outside?make('pylon',160,1080,ko.pylon):undefined
  const plates=ko&&line.code==='Kd'&&discs.has(st.stop.code)?
    [make('disc-prev',256,352,p=>ko.disc(p,prev)),make('disc-next',256,352,p=>ko.disc(p,next))]:undefined
  const charts=/^K[56]M?$/.test(line.code)?platformCharts(make):undefined
  return {...nine,charts,networkMap,poem,gateAd,flushHeader:!!ko?.flush,entrance,pylon,disc:plates,name,nameFor,plaque,cityGlass,exterior,liftName,geumjeong,geumjeongSos,dangsanTransfer,warning,caution,store,ads,towerAd,gangnamGuide,transferDown,updateBoard,
    column,pole,farPole,upright,guide,hubs,roofName,line1Entrance,platform,farPlatform,backPlatform,farBackPlatform,hangang,farHangang,exit,farExit,waiting,daiso,office,yongsanTransfer,
    map,led,farLed,stop,indicator,updateGuide,car,operator,mall,header,farHeader,refugeHeaders,headMap,wayfinding,
    korail,refreshLanguage,dispose:()=>kit.remove(keys)}
}
