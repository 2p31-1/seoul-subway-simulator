import {paintWayOut,wayOut} from './stations/line34-boards.ts'
import {lintel} from './platform-finish.ts'
import type {Line,Stop} from '../lines.ts'
import type {Platform} from '../course.ts'
import {displayLine} from '../identity.ts'
import {stationHouse} from './stations/houses.ts'
import {readings} from './signReadings.ts'
import {doorFinish} from './platform-finish.ts'
import {doorHead} from './stations/door-heads.ts'
import {boardEnglish,type Board,type BoardLook} from '../seoul/line1-boards.ts'

type Ctx=CanvasRenderingContext2D
const blue='#07559d',ink='#181f26',white='#fcfcf8',yellow='#ffd327'
// As printed on the window board (Commons: Namwirye station 821.jpg).
export const namwiryeReading='南慰礼   ナムイレ'
// The space and size available inside a transfer rondel differ from a map key.
// Keep the pair of short names together, particularly at Oksu and Wangsimni.
const transfers:Record<string,string>={
  Kc:'경의중앙',Kd:'수인분당',Ke:'공항철도',Kf:'경춘',Kg:'신분당',Kh:'경강',Ki:'서해',
  Kl:'우이신설',Kn:'신림',Ka:'인천1',Kb:'인천2',Ko:'GTX-A'
}
const stationReading=(s:Stop)=>{
  // Some AREX stops share the same characters across the two columns.
  const value=readings[s.name]??''
  const [a,b]=value.split(/\s+/)
  return a===b?a:value
}
// The network uses numeric shorthand. On the station sign the number
// is followed by its Korean reading and the street suffix.
const streetNames:Record<string,string>={
  '을지로입구':'Euljiro 1(il)-ga','을지로3가':'Euljiro 3(sam)-ga','을지로4가':'Euljiro 4(sa)-ga',
  '종로3가':'Jongno 3(sam)-ga','종로5가':'Jongno 5(o)-ga',
  '동대문역사문화공원':'Dongdaemun History & Culture Park',
  '홍대입구':'Hongik Univ.', '인천공항2터미널':"Incheon Int'l Airport Terminal 2"
}
const english=(s:Stop)=>streetNames[s.name]??s.en
const shortName=(s:Stop)=>s.name.length===2?s.name.split('').join('  '):s.name
const cityHall201='市厅   シチョン'
// "Korail" and "Seoul" are the local faces preloaded by World. Prefer
// Hangul-capable system fonts before the bundled Japanese glyphs.
const system='"Apple SD Gothic Neo","Malgun Gothic","Noto Sans KR","Noto Sans CJK KR","NanumGothic"'
export function stationFont(rail:boolean,t:string){
  if(/[一-龥ァ-ヶ]/.test(t))return system+',"Noto Sans JP Variable",sans-serif'
  return (rail?'"Korail","Korail Round Gothic","Korail Round Gothic Bold"':'"Seoul","SeoulNamsan"')+','+system+',sans-serif'
}
// AREX's white train, aircraft and track pictogram on the blue disc.
// Photos: Hongik Univ. 20260829 and Terminal 2 20181120-175312.
export function airportMark(p:Ctx,x:number,y:number,r:number){
  p.save();p.translate(x,y);p.scale(r/100,r/100)
  p.fillStyle='#159fda';p.beginPath();p.arc(0,0,100,0,Math.PI*2);p.fill()
  p.strokeStyle=white;p.lineWidth=7;p.lineJoin='round'
  p.stroke(new Path2D('M-36 20 Q-52 16 -42 -49 Q-39 -72 -21 -72 H21 Q39 -72 42 -49 Q52 16 36 20Z M-23 25L-51 72M23 25L51 72M-30 39H30M-42 58H42'))
  p.fillStyle=white
  p.fill(new Path2D('M-4 -24V-51Q0 -62 4 -51V-24L31 -10V-4L4 -10V1L13 7H-13L-4 1V-10L-31 -4V-10Z M-46 2H46V22Q46 31 33 31H-33Q-46 31 -46 22Z'))
  p.fillStyle='#159fda'
  for(const u of [-29,29]){p.beginPath();p.arc(u,15,6,0,Math.PI*2);p.fill()}
  p.restore()
}
export function isKorail(line:Line,code:string,outside=false){
  // Seoul Metro operates the original core of Line 1, Jichuk and Sadang.
  // Seoul express trains use the separate surface platforms at 133.
  return line.code.startsWith('K1')&&(!(+code>=124&&+code<=133)||code==='133'&&outside)
    ||line.code.startsWith('K3')&&+code<319||line.code.startsWith('K4')&&+code>=435
    ||displayLine(line.code).operator==='한국철도공사'
}
// The operator on a platform sign can differ from both the train operator
// and the line name. Incheon Transit covers Kkachiul through Seongnam.
export function signOperator(line:Line,code:string,outside=false){
  if(isKorail(line,code,outside))return {ko:'한국철도공사',en:'KORAIL'}
  if(/^K[ab]/.test(line.code)||line.code==='K7'&&+code>=751)
    return {ko:'인천교통공사',en:'Incheon Transit Corporation'}
  if(/^K[1-8]/.test(line.code))return {ko:'서울교통공사',en:'Seoul Metro'}
  const {operator,operatorEn}=displayLine(line.code)
  return {ko:operator,en:operatorEn}
}

// Violet, blue, sky, teal and green repeat along the line from Giheung.
/** Suin buildings with separate metal letters on the wall. */
export const plainFace=new Set(['K248','K249','K250','K260','K261','K262','K263','K264','K266','K267'])
// Surface stations of the Suin section with a blue board above the way in,
// and those with a name pylon in the forecourt.
export const suinGates=new Set([...plainFace,'K259'])
// Halls of the Gyeonggang Line with letters on a roof frame or on the wall,
// a blue board over the doors and a name pylon by the road.
export const kyFaces=new Set(['K412','K413','K415','K416','K417','K418','K419','K420'])
// Round plates on the columns between the tracks, photographed at Seolleung,
// Suseo, Taepyeong, Moran, Imae, Sunae, Jeongja, Migeum and Ori.
export const discs=new Set(['K215','K221','K224','K225','K227','K229','K230','K231','K232'])
export const pylons=new Set(['K248','K259','K263','K267'])
export const everlineHues=['#594a92','#3c69a8','#2683b3','#218d86','#3a9850']
/** Platforms of Line 1 rebuilt by 2021 in pale stone with steel lintels. */
export const renewed=new Set(['126','128','129'])
// Hanging signs of the Line 1 tunnel name fixed hubs, whatever the service.
// Read at Jonggak (#62, #4611), Jegi-dong (#5237), Dongmyo (#25647), Jongno
// 5-ga (#4433, #27843) and Seoul Station (#25566).
const hubNames:Record<string,string>={'종로3가':'Jongno 3(sam)-ga','시청':'City Hall','서울역':'Seoul Station','용산':'Yongsan',
  '신길':'Singil','신도림':'Sindorim','인천':'Incheon','천안':'Cheonan','신창':'Sinchang','동대문':'Dongdaemun',
  '청량리':'Cheongnyangni','광운대':'Kwangwoon Univ.','연천':'Yeoncheon'}
function line1Hubs(code:string,dir:number){
  const n=+code
  if(!(n>=125&&n<=133))return
  const names=dir<0?[...(n>128?['동대문']:[]),'청량리','광운대','연천']:
    n===133?['용산','신길','신도림','천안','인천']:
    n===129?['종로3가','시청','서울역','신도림','인천','신창']:
    n===127?['동대문','서울역','신도림','인천','천안']:
    n===125?['서울역','용산','신도림','신창','인천']:['서울역','신도림','신창','인천']
  return names.map(name=>({name,en:hubNames[name]})as Stop)
}

/** `low` marks a concourse below the tracks, whose exit boards point down. */
export function koreanSigns(line:Line,st:Platform,links:Line[],low=false){
  const s=st.stop,rail=isKorail(line,s.code,st.outside),nine=line.code.startsWith('K9')
  const modern=nine&&+s.code>=931,metro=/^K[1-4]/.test(line.code)
  const capsule=metro&&!rail||line.code.startsWith('Kd')&&!st.outside
  const gangnam=line.code==='K2'&&s.code==='222'
  const namwirye=line.code==='K8'&&s.code==='821'
  const jayang=line.code==='K7'&&s.code==='728'
  const cityHall=line.code==='K2'&&s.code==='201'
  const oksu3=line.code==='K3'&&s.code==='335'
  const oksuRail=line.code==='Kc'&&s.code==='K114'
  const color=line.color,name=s.name,extra=namwirye?namwiryeReading:cityHall?cityHall201:stationReading(s)
  const spaced=shortName(s)
  const kwangwoon=rail&&s.code==='119'
  // Door heads below ground on the Suin–Bundang line share one enamel strip.
  const suwon=(line.code==='Kd'||line.code==='Kh')&&!st.outside,kh=line.code==='Kh'
  const wangsimni=line.code==='Kd'&&s.code==='K210'
  const arex=line.code==='Ke',maglev=line.code==='Kp',gold=line.code==='Km'
  const airport=arex&&(s.code==='A10'||s.code==='A11')
  const hongik=arex&&s.code==='A03',hongikRail=line.code==='Kc'&&/^K31[1-5]$/.test(s.code)
  const unseo=arex&&s.code==='A08'
  const geumjeong=line.code==='K4'&&s.code==='443'
  const guroStation=rail&&s.code==='141'
  const everline=line.code==='Kk'?everlineHues[(Number(s.code.slice(1))-110)%5]:undefined
  const seoulMetro=signOperator(line,s.code,st.outside).ko==='서울교통공사'
  const uline=line.code.startsWith('Kj')&&/^U/.test(s.code)
  const directional=uline||seoulMetro||kwangwoon||suwon||hongikRail||rail&&st.outside||arex||maglev||gold
  function label(p:Ctx,t:string,x:number,y:number,size:number,w:number,c=ink,weight=700){
    p.font=weight+' '+size+'px '+stationFont(rail,t)
    p.fillStyle=c;p.textAlign='center';p.textBaseline='middle';p.fillText(t,x,y,w)
  }
  function badge(p:Ctx,x:number,y:number,r:number,value=s.code,tint=color,letter=white){
    p.fillStyle=tint;p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.fill()
    p.strokeStyle=white;p.lineWidth=r*.067;p.stroke()
    label(p,value,x,y+1,r*(value.length<3?1.19:.81),r*1.69,letter)
  }
  function transfer(p:Ctx,l:Line,x:number,y:number,r:number){
    badge(p,x,y,r,transfers[l.code]??displayLine(l.code).short,l.color)
  }
  function horizontal(p:Ctx,x:number,y:number,side:number,length:number,hue:string){
    p.save();p.translate(x,y);p.scale(side*length/50,length/50)
    p.fillStyle=hue;p.fill(new Path2D('M-25 -2H17L0 -19L3 -22L25 0L3 22L0 19L17 2H-25Z'));p.restore()
  }
  function up(p:Ctx,x:number,y:number,r:number,hue:string){
    p.save();p.translate(x,y);p.scale(r/52,r/52)
    p.fillStyle=hue;p.fill(new Path2D('M-5 52V-32L-40 3V-11L0-51L40-11V3L5-32V52Z'));p.restore()
  }
  function logo(p:Ctx,x:number,y:number,size:number){
    p.save();p.translate(x,y);p.transform(1,0,-.21,1,0,0)
    p.font='italic 900 '+size+'px Arial';p.fillStyle=white;p.textAlign='center'
    p.fillText('KORAIL',0,0,size*4.5);p.restore()
  }
  // Commons: Oksu Station (Gyeongui Jungang Line) 20220430 004.jpg.
  // The old enamel uses hollow numbered rings and an unbroken yellow blade.
  function oksuEnamel(p:Ctx,side:number,prev?:Stop,next?:Stop){
    p.fillStyle='#074396';p.fillRect(0,0,920,320)
    p.strokeStyle='#f2f2e8';p.lineWidth=3;p.strokeRect(2,2,916,316)
    function ring(value:string,x:number,y:number,r:number){
      p.beginPath();p.arc(x,y,r,0,Math.PI*2);p.lineWidth=1.9;p.strokeStyle=white;p.stroke()
      label(p,value,x,y,Math.round(r*.65),1.71*r,white,500)
    }
    ring(s.code,253,118,41)
    label(p,'옥   수',461,121,130,312,white)
    label(p,english(s),354,198,57,160,white)
    label(p,'玉  水',564,198,47,140,white)
    for(const [o,stop] of [[-side,prev],[side,next]] as const){
      if(!stop)continue
      const x=460+o*360
      ring(stop.code,x,125,23)
      label(p,shortName(stop),x,177,37,93,white)
      label(p,english(stop),x-19,211,16,70,white,500)
      label(p,stationReading(stop).split(' ')[0],x+37,211,13,37,white,500)
    }
    p.save();p.translate(460,235);p.scale(side,1);p.fillStyle=yellow
    p.fill(new Path2D('M-456 0H403L372 36H347L368 13H-456Z'));p.restore()
    logo(p,460,288,46)
  }
  // The long window rail at Oksu has a pale teal transfer strip above
  // the orange directional panel (20220430 001 and 20221228 002).
  function oksuWall(p:Ctx,side:number,prev?:Stop,next?:Stop){
    const orange='#df601c'
    p.fillStyle='#66b8af';p.fillRect(0,63,1536,45)
    p.fillStyle=orange;p.fillRect(0,108,1536,77)
    for(const [o,stop] of [[-side,prev],[side,next]] as const){
      if(!stop)continue
      const x=768+o*565
      p.fillStyle=white;p.beginPath();p.arc(x-137,146,22,0,Math.PI*2);p.fill()
      label(p,stop.code,x-137,146,21,38,orange)
      label(p,shortName(stop),x-58,148,41,102,white)
      label(p,english(stop),x+55,131,21,117,white,500)
      label(p,stationReading(stop),x+53,161,17,123,white,500)
      if(stop===next)horizontal(p,x+145,146,side,36,white)
    }
    p.fillStyle='#a1d3c6';p.fillRect(1187,63,316,45)
    horizontal(p,1211,86,-1,31,ink)
    label(p,'갈아타는 곳',1312,86,27,150)
    label(p,'Transfer',1443,86,19,97,ink,500)
    p.fillStyle='#f9f8fb';p.strokeStyle='#cc6614';p.lineWidth=17
    p.beginPath();p.roundRect(373,32,790,192,96);p.fill();p.stroke()
    badge(p,457,128,51,'335',orange)
    label(p,spaced,795,100,62,284)
    label(p,english(s),795,150,31,242,ink,500)
    label(p,extra,795,188,26,261,ink,500)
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
      label(p,english(stop),x-w*.23,y+(main?38:30),main?58:33,w*.51,white,500)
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
      const shade=forward?hue:'#8ba4cd'
      p.strokeStyle=shade;p.lineWidth=4;p.beginPath();p.arc(x-dir*148,134,41,0,Math.PI*2);p.stroke()
      label(p,current.code,x-dir*148,135,current.code.length<3?49:34,70,shade)
      label(p,current.name,x,108,51,187,shade)
      label(p,english(current),x,164,28,193,shade,500)
      return
    }else{
      const stripe=!nine&&!capsule
      label(p,current.name,x,138,49,215,stripe?white:hue)
      label(p,english(current),x,188,26,224,stripe?white:hue,500)
    }
    if(!forward)return
    p.save();p.translate(x+dir*144,159);p.scale(dir,1)
    p.fillStyle=nine?color:capsule&&!metro?ink:white
    p.fill(new Path2D('M-32 -38 L12 0 L-32 38 L-7 38 L37 0 L-7 -38 Z'));p.restore()
  }
  // Dark blade with the station's own colour in the middle. Both arrows
  // point the way the train leaves. Commons, Yongin EverLine signs.
  function everlineBoard(p:Ctx,side:number,prev?:Stop,next?:Stop){
    p.fillStyle='#33344c';p.fillRect(0,0,1536,320)
    p.fillStyle=everline!;p.fillRect(418,0,700,320)
    label(p,name,768,118,name.length>5?84:112,470,white)
    label(p,english(s),768,218,40,470,white,500)
    label(p,stationReading(s),768,270,27,300,white,500)
    for(const [o,stop] of [[-side,prev],[side,next]] as const){
      if(!stop)continue
      label(p,stop.name,768+o*556,112,62,290,white)
      label(p,english(stop),768+o*556,190,33,290,white,500)
      label(p,stationReading(stop),768+o*556,238,25,280,white,500)
    }
    for(const x of [482,1054]){
      p.fillStyle=(x<768)===(side<0)?'#23243a':everline!
      p.strokeStyle='#23243a';p.lineWidth=7
      p.beginPath();p.roundRect(x-54,106,108,108,14);p.fill();p.stroke()
      if(next)horizontal(p,x,160,side,78,white)
    }
  }
  function everlineExit(p:Ctx){
    const down=!['Y111','Y124'].includes(s.code)
    p.fillStyle=everline!;p.fillRect(0,0,1024,256)
    p.save();p.translate(118,128);if(down)p.rotate(Math.PI)
    up(p,0,0,76,white);p.restore()
    label(p,'나가는 곳',430,112,106,420,white)
    label(p,'Exit',760,86,54,180,white,500)
    label(p,'出口',760,152,46,180,white,500)
  }
  function board(p:Ctx,side:number,prev?:Stop,next?:Stop){
    if(everline)return everlineBoard(p,side,prev,next)
    if(oksuRail)return oksuEnamel(p,side,prev,next)
    if(oksu3)return oksuWall(p,side,prev,next)
    if(guroStation)return guro(p,side,prev,next)
    if(maglev){
      // A pale lozenge in a navy frame, without the neighbouring stops.
      p.clearRect(0,0,1536,320)
      p.beginPath();p.roundRect(14,14,1508,292,146)
      p.fillStyle='#ece9e2';p.fill();p.lineWidth=26;p.strokeStyle='#1f4c86';p.stroke()
      const w=Math.min(700,name.length*150)
      label(p,name,520,164,142,w,'#1c3f78')
      label(p,english(s),1130,124,64,520,'#1c3f78',500)
      label(p,stationReading(s).split(' ')[0],1130,204,58,480,'#1c3f78',500)
      return
    }
    if(airport){
      // The same charcoal wayfinding as the column at Terminal 2, fitted
      // to the horizontal recess above the doors and on the track wall.
      const t=s.code==='A10'?'1':'2',to=next?side:-side
      p.fillStyle='#29323f';p.fillRect(0,0,1536,320)
      airportMark(p,158,158,111)
      label(p,'인천공항 '+t+'터미널',615,88,74,575,white)
      label(p,"Incheon Int'l Airport Terminal "+t,614,172,43,569,white,500)
      label(p,'仁川国際空港 '+t+'ターミナル   仁川国际机场 '+t+'号航站楼',614,231,30,568,white,500)
      p.fillStyle=white;p.fillRect(935,32,4,256)
      const stop=next??prev
      if(!stop)return
      const x=1233-to*60,t2=stop.code==='A11'
      horizontal(p,1233+to*211,162,to,94,white)
      label(p,stop.name,x,t2?131:83,48,357,white)
      label(p,english(stop),x,t2?196:137,27,358,white,500)
      if(!t2){
        label(p,'서울역',x,210,46,349,white)
        label(p,'Seoul Station  ソウル駅  首尔站',x,262,25,350,white,500)
      }
      return
    }
    if(wangsimni){
      // 20230401 수인분당선 왕십리역 역명판. Dark text on gold badges
      // and a turned-down end on the yellow blade under the next station.
      const gold='#ffc328'
      p.fillStyle='#16498c';p.fillRect(0,0,1536,320)
      badge(p,530,71,58,s.code,gold,ink)
      label(p,name,796,69,92,344,white)
      label(p,english(s),800,142,49,389,white)
      label(p,extra,800,189,32,361,white,500)
      for(const [o,stop] of [[-side,prev],[side,next]] as const){
        if(!stop)continue
        const x=798+o*530,c=stop===next?white:'#a6b4c3'
        badge(p,x-137,116,39,stop.code,gold,ink)
        label(p,stop.name,x,113,49,183,c)
        label(p,english(stop),x,157,28,213,c,500)
        label(p,stationReading(stop),x,190,21,193,c,500)
      }
      p.fillStyle=gold;p.fillRect(49,219,1438,20)
      if(next)p.fillRect(side>0?1467:49,219,20,51)
      logo(p,768,278,39)
      return
    }
    if(unseo){
      // A08 Unseo Station Sign.JPG predates Yeongjong. Use the current
      // route's adjacent stations inside the older window-mounted shell.
      p.fillStyle='#172f46';p.beginPath();p.roundRect(0,0,1536,320,160);p.fill()
      badge(p,540,147,68,s.code,'#13689c')
      label(p,spaced,803,108,104,326,white)
      label(p,english(s),744,224,56,221,'#f7d99a')
      label(p,'雲西',926,224,47,113,'#f7d99a')
      for(const [o,stop] of [[-side,prev],[side,next]] as const){
        if(!stop)continue
        const x=768+o*490
        label(p,stop.name,x,105,45,246,white)
        label(p,stop.code==='A09'?'Cargo Terminal':english(stop),x,159,28,241,white,500)
        label(p,stationReading(stop).split(' ')[0],x,201,23,219,white,500)
        if(stop===next)horizontal(p,768+o*667,154,o,75,white)
      }
      return
    }
    p.fillStyle=rail&&!capsule?blue:modern?'#22262b':white;p.fillRect(0,0,1536,320)
    if(rail&&!capsule){
      // The blade turns down in a slanted hook under the next station.
      p.fillStyle='#f3b01f';p.save();p.translate(768,0);p.scale(side,1)
      p.fill(new Path2D(next?'M-714 219H714L672 270H640L666 238H-714Z':'M-714 219H714V238H-714Z'));p.restore()
      badge(p,521,113,75)
      label(p,spaced,838,78,94,415,white)
      label(p,english(s),836,152,39,452,white)
      label(p,extra,836,192,28,443,white,500)
      logo(p,768,281,40)
    }else if(nine){
      const hue=modern?white:ink
      p.fillStyle=color;p.fillRect(0,281,1536,18)
      badge(p,481,154,81)
      label(p,name,823,93,105,493,hue)
      label(p,english(s),823,180,46,495,hue,500)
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
      label(p,english(s),865,189,43,473)
      label(p,extra,865,242,32,467,ink,500)
    }else{
      p.fillStyle=color;p.fillRect(0,86,1536,141)
      p.fillStyle=white;p.fill(new Path2D('M355 80L434 257H1102L1181 80Z'))
      p.fillStyle=color;p.beginPath();p.roundRect(651,-69,234,158,67);p.fill()
      badge(p,768,54,47)
      label(p,name,768,162,99,545)
      label(p,english(s),768,242,43,575)
      label(p,extra,768,294,29,598,ink,500)
    }
    adjacent(p,prev,-side,false);adjacent(p,next,side,true)
  }
  // City Hall photograph, mediahub.seoul.go.kr/archives/2007663.
  // Jayang uses the lower dotted station diagram too, with the line number
  // beside the name to leave room for the two park aliases.
  function columnDiagram(p:Ctx,side:number,prev?:Stop,next?:Stop){
    p.fillStyle='#fcfbf9';p.fillRect(0,0,384,512)
    p.strokeStyle=jayang?'#292a2c':color;p.lineWidth=jayang?9:15;p.strokeRect(4,4,376,504)
    if(jayang){
      badge(p,78,87,38,'728','#6b7621')
      label(p,spaced,225,89,81,186)
      label(p,'(뚝섬한강공원)',193,178,43,292)
      label(p,'Jayang',193,232,34,246,ink,500)
      label(p,'(Ttukseom Hangang Park)',193,264,22,306,ink,500)
      label(p,extra,193,300,22,254,ink,500)
    }else{
      badge(p,192,85,59)
      label(p,spaced,192,194,88,272)
      label(p,english(s),192,263,42,286,ink,500)
      label(p,extra,192,302,31,300,ink,500)
    }
    p.strokeStyle='#4e5054';p.lineWidth=2.6;p.setLineDash([3,2])
    p.beginPath();p.moveTo(38,351);p.lineTo(346,351);p.stroke();p.setLineDash([])
    p.beginPath();p.arc(192,351,9,0,Math.PI*2);p.fillStyle=white;p.fill();p.stroke()
    if(next)horizontal(p,192+side*156,351,side,27,ink)
    for(const [o,stop] of [[-side,prev],[side,next]] as const){
      if(!stop)continue
      const x=192+o*86,hue=stop===next?ink:'#747778'
      p.fillStyle=hue;p.beginPath();p.arc(x,351,5,0,Math.PI*2);p.fill()
      if(cityHall)badge(p,x,351,18,stop.code)
      label(p,stop.name,x,402,34,156,hue)
      label(p,english(stop),x,441,18,159,hue,500)
      const sub=stop.name==='청담'?'清潭   チョンダム':stop.name==='건대입구'?'建国大学   コンデイック':stationReading(stop)
      label(p,sub,x,465,14,158,hue,500)
    }
  }
  function pillar(p:Ctx,side=1,prev?:Stop,next?:Stop){
    if(uline){
      // Amber plate with an upright name over a charcoal foot. The plate is
      // four times as tall as it is wide.
      p.save();p.scale(384/280,512/1024)
      p.fillStyle='#e39a21';p.fillRect(0,0,280,650)
      p.fillStyle='#2e3032';p.fillRect(0,650,280,374)
      const size=Math.min(150,560/name.length),chars=[...name]
      chars.forEach((c,i)=>label(p,c,140,325+(i-(chars.length-1)/2)*size*1.12,size,190))
      label(p,english(s),140,715,40,250,'#c9cbcc',500)
      p.fillStyle='#e39a21';p.beginPath();p.arc(140,870,98,0,Math.PI*2);p.fill()
      label(p,'의정부',140,834,46,160);label(p,'경전철',140,884,46,160)
      label(p,'U-Line',140,930,26,130,ink,500)
      p.restore()
      return
    }
    if(cityHall||jayang)return columnDiagram(p,side,prev,next)
    if(oksuRail){
      // KRIC, 2026-02-27, photograph 124. A vertical station panel
      // and a separate notice below it, mounted on a steel column.
      p.fillStyle='#13386e';p.fillRect(0,0,288,1024)
      label(p,'옥',144,151,168,188,white)
      label(p,'수',144,562,168,188,white)
      label(p,'Oksu',144,736,91,224,white)
      label(p,'玉 水',144,844,77,223,white)
      logo(p,144,948,53)
      return
    }
    if(oksu3){
      p.fillStyle='#203438';p.fillRect(0,0,256,512)
      up(p,128,112,79,white)
      badge(p,128,285,85,'경의중앙','#5facae')
      label(p,'갈아타는 곳',128,415,38,228,white)
      label(p,'Transfer   换乘   乗換',128,464,20,230,white,500)
      return
    }
    const dark=rail&&!capsule||modern,hue=dark?white:ink
    p.fillStyle=rail&&!capsule?blue:modern?ink:white;p.fillRect(0,0,384,512)
    p.strokeStyle=rail&&!capsule?white:color;p.lineWidth=9;p.strokeRect(9,9,366,494)
    badge(p,192,126,84)
    label(p,spaced,192,286,89,327,hue)
    label(p,english(s),192,375,47,339,hue)
    label(p,extra,192,441,31,336,hue,500)
  }
  // Blue strip on the columns of the Gyeongui-Jungang and Gyeongchun lines:
  // #34080, #34082, #33363, #25299 and #33470.
  function upright(p:Ctx){
    p.fillStyle='#1a4aa5';p.fillRect(0,0,256,848)
    const chars=[...shortName(s).replaceAll(' ','')],n=chars.length,step=Math.min(172,540/n)
    chars.forEach((c,i)=>label(p,c,128,(n<3?160:112)+i*step*(n<3?1.35:1),Math.min(150,step*.95),190,white))
    label(p,english(s),128,612,44,232,white,500)
    label(p,stationReading(s).split(' ')[0],128,680,40,200,white,500)
    logo(p,128,776,42)
  }
  // Commons: 20200704 뚝섬유원지역(장암방면). The opposite concourse
  // has the river exits. Landmark wording on that side is approximate.
  function jayangExit(p:Ctx,park:boolean){
    p.fillStyle='#20212b';p.fillRect(0,0,1024,256)
    p.fillStyle='#ffbd27';p.fillRect(7,8,520,240)
    label(p,'나가는 곳',264,80,92,365)
    label(p,'Way Out   出 口',264,189,61,370,ink,600)
    p.fillStyle=white;p.fillRect(529,8,308,240);p.fillRect(839,8,178,240)
    const locations=park?[
      ['2','뚝섬한강공원','Ttukseom Hangang Park'],['3','한강플플','Hangang Play Play']
    ]:[
      ['1','자양3동','Jayang 3(sam)-dong'],['4','자양4동','Jayang 4(sa)-dong']
    ]
    for(const [i,[n,ko,en]] of locations.entries()){
      p.strokeStyle=ink;p.lineWidth=3;p.beginPath();p.arc(566,60+110*i,20,0,Math.PI*2);p.stroke()
      label(p,n,566,61+i*110,29,31)
      label(p,ko,691,60+i*110,44,199)
      label(p,en,706,105+i*110,27,234,ink,500)
    }
    p.save();p.translate(927,128);p.scale(park?-1:1,1);p.fillStyle=ink
    p.fill(new Path2D('M-62-16H8L-32-60H9L64 0L9 60H-32L8 16H-62Z'));p.restore()
  }
  // Gimpo Goldline: black cases with a yellow exit panel, and the line's
  // white rondel on the signs to the trains.
  function goldCase(p:Ctx,w:number){
    p.fillStyle='#1d1f22';p.fillRect(0,0,w,256)
  }
  function goldHeader(p:Ctx,side:number,prev?:Stop,next?:Stop){
    // The words stand on the white door head itself, over its golden line.
    const tone='#a98a2c'
    badge(p,name.length>3?262:306,38,21,s.code,tone)
    label(p,spaced,name.length>3?378:392,38,40,190)
    label(p,english(s),384,78,20,250,ink,500)
    label(p,extra,384,104,16,250,ink,500)
    for(const [o,stop] of [[-side,prev],[side,next]] as const){
      if(!stop)continue
      const x=384+o*262,hue=stop===next?ink:'#a4a6a6'
      label(p,shortName(stop),x,44,27,130,hue)
      label(p,english(stop),x,74,14,150,hue,500)
      label(p,stationReading(stop),x,94,11,150,hue,500)
      if(stop===next)horizontal(p,384+o*166,50,o,30,tone)
    }
  }
  // Dobongsan, photographs 832, 41190 and 41455: a long white board in a
  // dark frame. Drawn at twice the height for a face eight times as wide.
  function dobongsanExit(p:Ctx){
    p.save();p.scale(1,2)
    p.fillStyle='#23262b';p.fillRect(0,0,1024,128)
    p.fillStyle='#f4f3ee';p.fillRect(6,8,1012,112)
    up(p,52,64,34,ink)
    for(const [n,ko,en,x,y] of [['1','도봉산입구','Dobongsan Mt.',112,38],['2','서울창포원','Iris Garden',112,90],['3','환승센터','Transfer Center',300,64]] as const){
      p.fillStyle=yellow;p.fillRect(x-14,y-14,28,28);label(p,n,x,y+1,22,24,ink)
      label(p,ko,x+88,y-6,24,136,ink);label(p,en,x+88,y+14,12,136,ink,500)
    }
    p.fillStyle=yellow;p.fillRect(470,8,196,112)
    label(p,'나가는 곳',568,49,42,176,ink,600);label(p,'Exit   出口',568,92,22,160,ink,500)
    label(p,'갈아타는 곳',768,49,38,172,ink);label(p,'Transfer  换乘  乗換',768,90,18,172,ink,500)
    badge(p,908,64,34,'1','#1f4f9e')
    p.strokeStyle=ink;p.lineWidth=9;p.beginPath();p.arc(976,54,17,Math.PI,0);p.lineTo(993,84);p.stroke()
    p.fillStyle=ink;p.fill(new Path2D('M944 54H974L959 80Z'))
    p.restore()
  }
  function exit(p:Ctx,far=false){
    if(everline)return everlineExit(p)
    if(gold){
      goldCase(p,1024)
      up(p,92,128,78,white)
      p.fillStyle=yellow;p.fillRect(212,14,512,228)
      label(p,'나가는 곳',404,128,84,300,ink,600)
      label(p,'Exit',650,94,48,110,ink,500)
      label(p,'出口',650,166,42,110,ink,500)
      up(p,936,128,78,white)
      return
    }
    // Kwangwoon (Commons: Seongbuk station exit sign.JPG) has an
    // arrow on yellow. Gangnam has a separate transfer sign before the stairs.
    const combined=!gangnam&&links.length>0
    if(uline){
      // Amber over charcoal. The concourse lies below the platforms.
      p.fillStyle='#e39a21';p.fillRect(0,0,1024,180)
      p.fillStyle='#35322f';p.fillRect(0,180,1024,76)
      p.fillStyle=white;p.strokeStyle=ink;p.lineWidth=6
      p.beginPath();p.roundRect(236,20,140,140,22);p.fill();p.stroke()
      p.save();p.translate(306,90);p.scale(1,-1);up(p,0,0,50,ink);p.restore()
      label(p,'나가는 곳',590,72,78,370)
      label(p,'Exit | 出口',520,138,36,240,ink,500)
      label(p,'엘리베이터  Elevator',290,219,34,400,white)
      label(p,'화장실  Toilet',750,219,34,330,white)
      return
    }
    if(line.code==='Kl'){
      // Black board with a yellow field for the way out.
      p.fillStyle='#1d1e20';p.fillRect(0,0,1024,256)
      p.fillStyle='#f2c51d';p.fillRect(26,40,560,176)
      label(p,'나가는 곳',246,106,72,300)
      label(p,'Exit   出口',246,174,40,300,ink,500)
      up(p,484,128,88,ink)
      if(links.length)label(p,'갈아타는 곳',800,128,52,360,white)
      else for(const [i,t] of ['1','2'].entries()){
        p.strokeStyle='#f2c51d';p.lineWidth=6;p.strokeRect(690+i*130,82,92,92)
        label(p,t,736+i*130,130,66,80,'#f2c51d')
      }
      return
    }
    if(jayang)return jayangExit(p,far)
    if(line.code==='K7'&&s.code==='710')return dobongsanExit(p)
    // Sangbong, photograph 20166: a white board with a coloured field for
    // each of the lines on the surface.
    if(line.code==='K7'&&s.code==='720'){
      p.fillStyle='#f3f4f2';p.fillRect(0,0,1024,256)
      label(p,'출구',84,98,76,140,ink,600)
      label(p,'Exit  出口',84,174,34,140,ink,500)
      for(const [n,x] of [['1',206],['8',328]] as const){
        p.fillStyle='#f5b52e';p.fillRect(x-36,82,72,92)
        label(p,n,x,130,76,60,ink)
      }
      label(p,'…',267,128,40,40,ink)
      for(const [i,[color,to,from,name]] of ([['#2f6db0','서울역','강릉','KTX'],['#4fb39b','문산','용문','경의중앙'],['#1f8f74','망우','춘천','경춘선']] as const).entries()){
        const x=384+i*178
        p.fillStyle=color;p.fillRect(x,8,176,240)
        label(p,to,x+44,78,44,78,white);label(p,from,x+44,176,44,78,white)
        badge(p,x+128,128,43,name,white,color)
      }
      up(p,974,128,42,ink)
      return
    }
    // Byeollae (photograph 6610) and Seongnam (21113) share the board with
    // the way to the other line, exit numbers and an arrow.
    if(links.length&&(line.code==='K7'&&s.code==='761'||line.code==='K8'&&s.code==='804')){
      const west=line.code==='K7',field=west?14:438,hue=west?'#f2d21e':'#f0a02c',word=west?724:266
      p.fillStyle='#2b2a2c';p.fillRect(0,0,1024,256)
      p.fillStyle=hue;p.fillRect(field,20,300,216)
      label(p,'나가는 곳',field+150,102,70,280,ink)
      label(p,'Exit   出口',field+150,184,40,240,ink,500)
      for(const [i,n] of (west?['1','2','3','4','7','8']:['6','7']).entries()){
        const x=west?352+i%3*50:796+i*62,y=west?92+Math.floor(i/3)*72:128
        p.fillStyle=hue;p.fillRect(x-21,y-28,42,56)
        label(p,n,x,y+2,44,34,ink)
      }
      label(p,'갈아타는 곳',word,100,62,270,white)
      label(p,'Transfer  换乘',word,178,34,250,white,500)
      transfer(p,links[0],west?940:68,128,58)
      up(p,west?536:952,128,60,white)
      return
    }
    // Namwirye, 6318: an orange field on a dark board. The extensions
    // of Lines 7 and 8 use the same kind.
    if(line.code==='K7'&&Number(s.code)>=751||line.code==='K8'&&(Number(s.code)<=809||s.code==='821')){
      p.fillStyle='#2b2a2c';p.fillRect(0,0,1024,256)
      p.fillStyle='#f0a02c';p.fillRect(14,20,640,216)
      label(p,'나가는 곳',250,128,96,420,ink)
      label(p,'Exit',560,98,52,170,ink,500);label(p,'出口',560,164,42,170,ink,500)
      if(namwirye)for(const n of [1,2,3,4,5]){
        p.fillStyle='#f0a02c';p.fillRect(640+n*36,104,30,48)
        label(p,String(n),655+n*36,129,34,26,ink)
      }
      up(p,890,128,66,white)
      return
    }
    if(hongik){
      // 20260829 인천국제공항철도 홍대입구역 승강장.
      p.fillStyle='#414b51';p.fillRect(0,0,1024,256)
      up(p,63,127,61,white);up(p,961,127,61,white)
      badge(p,179,127,61,'경의중앙','#67b1a9')
      badge(p,845,127,61,'2','#168946')
      for(const x of [324,700]){
        label(p,'갈아타는 곳',x,102,30,141,white)
        label(p,'Transfer',x,147,21,136,white,500)
      }
      label(p,'나가는 곳',512,103,43,201,yellow)
      label(p,'Exit   出口',512,157,29,193,yellow,500)
      return
    }
    if(oksu3||oksuRail){
      p.fillStyle=oksuRail?'#0d5596':'#f7f5ef';p.fillRect(0,0,1024,256)
      p.strokeStyle='#292c30';p.lineWidth=11;p.strokeRect(4,4,1016,248)
      const hue=oksuRail?white:ink
      if(oksu3){
        p.fillStyle='#7bc8b1';p.fillRect(453,14,94,228)
        label(p,'경의',500,101,38,84)
        label(p,'중앙',500,149,38,84)
        badge(p,639,127,78,'경의중앙','#66b7ae')
        up(p,793,125,69,ink)
        p.fillStyle=yellow;p.fillRect(20,32,230,190)
        label(p,'나가는 곳',135,101,50,208)
        label(p,'Exit  出口',135,166,38,208,ink,500)
        label(p,'갈아타는 곳',352,107,37,191,hue)
        label(p,'Transfer',352,155,27,191,hue,500)
      }else{
        up(p,94,126,76,hue)
        badge(p,244,125,77,'3','#e86b1b')
        label(p,'갈아타는 곳',498,95,65,308,hue)
        label(p,'Transfer   换乘   乗換',498,162,31,312,hue,500)
        p.fillStyle=yellow;p.fillRect(677,32,211,190)
        label(p,'나가는 곳',782,102,48,198)
        label(p,'Exit  出口',782,167,38,197,ink,500)
      }
      // Staircase pictogram at the end of the lightbox.
      const x=oksu3?927:962
      p.save();p.translate(x,124);p.scale(oksu3?-1.03:.78,1)
      p.fillStyle=hue;p.fill(new Path2D('M-64 57V37H-22V5H12V-27H43V-57H63V-6H31V26H-2V57Z'))
      p.restore()
      return
    }
    if(seoulMetro&&combined){
      // Seoul Institute, 2016-CR-06-02, pp. 17–18. At a transfer the
      // dark portion and the coloured route symbols have their own space.
      p.fillStyle='#24272c';p.fillRect(0,0,1024,256)
      up(p,81,126,low?-74:74,white)
      p.fillStyle=yellow;p.fillRect(142,15,369,226)
      label(p,'나가는 곳',326,95,78,334,ink,600)
      label(p,'Exit     出口',326,179,45,308,ink,500)
      const routes=links.slice(0,4),step=Math.min(104,433/routes.length)
      label(p,'갈아타는 곳',762,51,62,368,white)
      label(p,'Transfer   换乘   乗換',762,107,33,379,white,500)
      routes.forEach((l,i)=>transfer(p,l,762+(i-(routes.length-1)/2)*step,184,step*.48))
      return
    }
    if(arex){
      // Every airport railway platform but Hongik Univ.: yellow letters and a stair symbol on charcoal.
      p.fillStyle='#26282b';p.fillRect(0,0,1024,256)
      label(p,'나가는 곳',430,128,104,470,yellow,600)
      label(p,'Way Out',742,96,46,170,yellow,500)
      label(p,'出口',742,160,42,170,yellow,500)
      p.strokeStyle=white;p.lineWidth=17
      p.stroke(new Path2D('M78 196H112V160H146V124H180V88H214'))
      return
    }
    if(!combined&&wayOut(line,s.code))return paintWayOut(p,name,low)
    if(kh&&!combined){
      // Amber boards of the Gyeonggang line (photographs 680, 6028, 19704,
      // 19707, 19724 and 30662), lemon at Seongnam and Chowol (6904 and 673).
      // Only Sindundoyechon leaves upwards in the open.
      const board=s.code==='K410'?'#e9e73a':s.code==='K414'?'#f7dd2e':'#efb02c'
      const numbers=({K415:'1 2',K418:'1',K420:'1 2'} as Record<string,string>)[s.code]
      const down=['K412','K413','K415','K417','K418','K419','K420'].includes(s.code)
      p.fillStyle=board;p.fillRect(0,0,1024,256)
      p.save();p.translate(104,128);if(down)p.scale(1,-1)
      p.fillStyle=ink;p.fill(new Path2D('M-9 88V-46L-46 -9V-36L0 -84L46 -36V-9L9 -46V88Z'))
      p.restore()
      for(const [i,n] of (numbers?.split(' ')??[]).entries()){
        p.fillStyle=ink;p.fillRect(196+i*104,78,86,100)
        label(p,n,239+i*104,130,72,70,board,600)
      }
      const x=numbers?690:580
      label(p,'나가는 곳',x,104,100,430,ink,600)
      label(p,'Way out   出口',x,196,44,330,ink,500)
      return
    }
    // Amber on the maglev, with the arrow up although the stairs go down: 466 and 6440.
    p.fillStyle=maglev?'#efa71f':yellow;p.fillRect(0,0,1024,256)
    if(!gangnam){
      p.save();if(low&&!maglev){p.translate(0,250);p.scale(1,-1)}
      p.fillStyle=ink;p.fill(new Path2D('M78 211V93L25 146V106L92 39L159 106V146L106 93V211Z'));p.restore()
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
    routes.forEach((l,i)=>transfer(p,l,878+(i-(routes.length-1)/2)*step,185,step*.46))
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
  // Bokjeong, photographs 305 and 25029: the board over the stairs down to
  // the Suin-Bundang Line, in four panels framed in black.
  function transferDown(p:Ctx){
    const orange='#e9a23a'
    if(s.code==='811'){
      // Cheonho, photographs 41448 to 41450: a dark board to Line 5.
      p.fillStyle='#24262b';p.fillRect(0,0,1536,256)
      p.fillStyle=white;p.fill(new Path2D('M94 48H122V142L154 112V150L108 202L62 150V112L94 142Z'))
      badge(p,290,126,76,'5','#8b50a4')
      label(p,'하남검단산 · 마천',640,92,66,500,white);label(p,'Hanam Geomdansan · Macheon',640,176,34,500,white,500)
      label(p,'갈아타는 곳',1210,92,96,520,white);label(p,'Transfer  换乘  乗り換え',1210,182,48,540,white,500)
      return
    }
    p.fillStyle='#22252a';p.fillRect(0,0,1536,256)
    for(const [x,w,c] of [[10,196,'#d3ccbe'],[210,206,'#eef0f2'],[420,214,orange],[638,888,'#eef0f2']] as const){p.fillStyle=c;p.fillRect(x,10,w,232)}
    p.fillStyle=ink;p.fill(new Path2D('M94 48H122V142L154 112V150L108 202L62 150V112L94 142Z'))
    p.fillStyle=orange;p.beginPath();p.arc(313,126,80,0,Math.PI*2);p.fill()
    label(p,'수인·분당',313,112,44,152);label(p,'Suin-Bundang',313,152,23,134,ink,600)
    label(p,'청량리',514,54,54,160);label(p,'Cheongnyangni',527,97,25,170,ink,500)
    label(p,'인천',496,154,54,120);label(p,'Incheon',496,200,27,110,ink,500)
    label(p,'갈아타는 곳',1082,92,96,520);label(p,'Transfer  换乘  乗り換え',1082,182,52,560,ink,500)
  }
  function stationFace(p:Ctx){
    if(everline){
      // Raised metal letters without a backing panel.
      label(p,name+'역',640,100,142,1100,'#f0f0ea')
      label(p,english(s)+'  '+stationReading(s),640,212,56,1000,'#f0f0ea',600)
      return
    }
    if(line.code==='Kd'&&plainFace.has(s.code)){
      // Raised navy letters on the panels or glass, without a board.
      const color=['K260','K261'].includes(s.code)?'#3c6fbe':'#2a3a75'
      label(p,name+'역',640,98,name.length>5?120:155,1200,color)
      label(p,english(s)+' Station',640,212,50,1000,color,600)
      return
    }
    if(line.code==='Kh'&&kyFaces.has(s.code)){
      // Photographs 18851, 19308, 19310, 19315, 19793 and 19797.
      const navy='#234a86'
      label(p,name+'역',640,94,name.length>4?146:165,1240,navy)
      label(p,english(s)+' Station',640,214,56,1100,navy,600)
      return
    }
    if(jayang){
      // Blue cladding with raised lettering. Jayang Station 20260416.jpg.
      const navy='#172448'
      p.strokeStyle='#232e5f';p.lineWidth=14;p.beginPath();p.arc(64,129,44,0,Math.PI*2);p.stroke()
      p.beginPath();p.moveTo(19,139);p.lineTo(58,131);p.lineTo(70,117);p.lineTo(109,111);p.stroke()
      label(p,'서울교통공사',255,129,47,265,navy)
      badge(p,463,127,51,'7','#66761d')
      label(p,'자 양 역',714,127,104,353,navy)
      label(p,'(뚝섬한강공원)',1076,133,54,352,navy)
      return
    }
    // Separate blue letters stand on the airport railway headhouses.
    if(maglev){
      label(p,name+'역',640,92,142,1240,'#3b9bd6')
      label(p,english(s)+' Station',640,206,62,1240,'#3b9bd6',600)
      return
    }
    if(arex){
      label(p,name+'역',640,88,150,1240,'#1f5fa8')
      label(p,english(s)+' Station',640,206,60,1240,'#1f5fa8',600)
      return
    }
    if(stationHouse(line.code,s.code)){
      // Separate blue letters on the wall or glass, white on the louvres
      // of Dorasan. Some stations have a blue panel and Yangjeong a green one.
      const panel={K333:'#2468b4',K320:'#2f6cb8',K331:'#2f6cb8',K125:'#2c7a68',K317:'#2560c0',K337:'#5a7fd0',K336:'#2357a5',K123:'#4f8fd6',K126:'#2f68b4',K319:'#2f68b4'}[s.code],ink=panel||s.code==='K338'?white:'#2453a8',wide=panel?620:900
      if(panel){p.fillStyle=panel;p.fillRect(290,0,700,256)}
      label(p,name+'역',640,92,150,wide,ink)
      label(p,english(s)+' Station',640,212,60,wide,ink,600)
      return
    }
    p.fillStyle=blue;p.fillRect(0,0,1280,256)
    label(p,name+'역',640,98,155,792,white)
    label(p,english(s)+' Station',640,212,53,781,white,500)
    logo(p,131,61,54)
  }
  // Board above the entrances of the Suin section, 2016 to 2023 photographs.
  function suinGate(p:Ctx){
    p.fillStyle=line.code==='Kh'?'#1a4fc0':'#1c5fb4';p.fillRect(0,0,1280,160)
    if(line.code==='Kh'){
      // White ring with the code over the line name (19316, 27287 and 32995).
      p.strokeStyle=white;p.lineWidth=5;p.beginPath();p.arc(104,80,52,0,Math.PI*2);p.stroke()
      label(p,s.code,104,60,27,80,white,600)
      label(p,'경강선',104,95,28,86,white,600)
    }else{
      p.fillStyle='#f3b72c';p.beginPath();p.arc(104,80,49,0,Math.PI*2);p.fill()
      label(p,s.code,104,80,34,88,'#26334d')
    }
    label(p,name,470,82,96,560,white)
    label(p,english(s),930,54,42,330,white,500)
    label(p,stationReading(s),930,110,38,330,white,500)
    label(p,'출입구',1186,80,36,130,white,600)
  }
  // Amber ring with the station inside, and the station on the reader's left
  // on a small plate below it. The rest of the texture is cut away.
  function disc(p:Ctx,left:Stop|undefined){
    const amber='#c98a1e',yellow='#f0b61c'
    p.clearRect(0,0,256,352)
    p.fillStyle=amber;p.beginPath();p.arc(128,126,124,0,Math.PI*2);p.fill()
    p.fillStyle=white;p.beginPath();p.arc(128,126,90,0,Math.PI*2);p.fill()
    p.fillStyle=yellow;p.beginPath();p.arc(128,72,29,0,Math.PI*2);p.fill()
    label(p,s.code,128,73,25,54,ink)
    label(p,[...name].join(name.length<4?'  ':''),128,130,41,150,ink)
    label(p,english(s),128,162,20,140,ink,600)
    label(p,stationReading(s),128,185,18,120,ink,600)
    if(!left)return
    p.fillStyle='#24292c';p.fillRect(19,294,218,54)
    p.fillStyle=white;p.fillRect(24,299,208,44)
    label(p,'←',46,320,38,40,ink,800)
    p.fillStyle=yellow;p.beginPath();p.arc(91,321,20,0,Math.PI*2);p.fill()
    label(p,left.code,91,322,16,38,ink)
    label(p,shortName(left),171,314,24,108,ink)
    label(p,english(left),171,334,13,108,ink,600)
  }
  // Upright name on the pylon in the forecourt.
  function pylon(p:Ctx){
    if(everline){
      // Tall board on the pavement: code, train mark, upright name, romanized
      // name down the right side. Kangnam Univ. to Jeondae·Everland, 2021 to 2026.
      p.fillStyle=everline;p.fillRect(0,0,160,1080)
      label(p,s.code,80,40,34,130,white,600)
      p.fillStyle=white;p.beginPath();p.roundRect(42,66,76,76,14);p.fill()
      p.fillStyle=everline;p.beginPath();p.roundRect(58,78,44,40,8);p.fill()
      p.fillStyle=white;p.fillRect(64,86,32,15)
      p.fillStyle=everline;p.fillRect(56,122,48,6)
      const word=[...name.replace('·','')],step=Math.min(112,560/word.length)
      word.forEach((letter,i)=>label(p,letter,66,212+step*i,step*.9,104,white))
      p.save();p.translate(134,166);p.rotate(Math.PI/2);p.font='600 30px '+stationFont(rail,'A')
      p.fillStyle=white;p.textAlign='left';p.textBaseline='middle';p.fillText(english(s),0,0,560);p.restore()
      label(p,'출구',80,1010,42,140,white,600)
      return
    }
    p.fillStyle='#1c69b8';p.fillRect(0,0,256,1080)
    const word=[...name+'역'],step=Math.min(188,680/word.length)
    word.forEach((letter,i)=>label(p,letter,128,150+step*i,step*.92,220,white))
    const y=150+step*word.length
    label(p,english(s),128,y+18,50,226,white,600)
    label(p,'Station',128,y+78,46,226,white,600)
    label(p,stationReading(s),128,y+142,42,226,white,500)
  }
  // Airport maglev, photographed 2016 to 2023: blue boards over the street
  // stairs, and a blue sign with the coming stops and an arrow above the platform.
  function entrance(p:Ctx){
    p.fillStyle='#2b7dcd';p.fillRect(0,0,1280,256)
    label(p,name+'역',400,128,130,640,white)
    label(p,english(s)+' Station',930,128,54,360,white,500)
  }
  // Boards over the platforms of Line 1. The arrow points to the track, so
  // each face has its own print: to = 1 right, -1 left, 0 without an arrow.
  function guide(p:Ctx,look:BoardLook,{names,number}:Board,to:number){
    const ground={blue:'#1c50a0',light:'#1a6fb6',navy:'#1e2550',black:'#1f2226'}[look.ground]
    p.fillStyle='#a9adb0';p.fillRect(0,0,1024,208)
    p.fillStyle=ground;p.fillRect(7,7,1010,194)
    // Lay the board out from the arrow inwards, then mirror the positions.
    const s=to<0?-1:1,at=(u:number)=>512+s*(512-u)
    let u=30
    if(to){horizontal(p,at(u+62),104,s,124,white);u+=146}
    if(number){
      if(look.figure==='box'){p.strokeStyle=white;p.lineWidth=5;p.beginPath();p.roundRect(at(u+50)-46,48,92,112,12);p.stroke()}
      label(p,number,at(u+50),106,look.figure==='box'?88:138,88,white)
      u+=116
    }
    if(look.roundel){
      p.fillStyle=look.ground==='navy'||look.ground==='black'?'#2c78bd':ground
      p.beginPath();p.arc(at(u+52),104,46,0,Math.PI*2);p.fill()
      p.strokeStyle=white;p.lineWidth=4;p.stroke()
      label(p,'1호선',at(u+52),95,31,80,white);label(p,'Line 1',at(u+52),125,18,60,white,500)
      u+=118
    }
    // The names keep their order whichever way the arrow points.
    const list=to>0?[...names].reverse():names
    const width=994-u,count=list.map(t=>Math.max(2.6,t.length)+.7),sum=count.reduce((a,b)=>a+b,0)
    const size=Math.min(66,width/sum)
    let v=u+Math.max(0,Math.min(18,width-sum*size))
    list.forEach((t,i)=>{
      const w=count[i]*size,x=at(v+w/2),english=boardEnglish(t)
      label(p,t,x,84,size,w-size*.2,white)
      label(p,english,x,143,Math.min(27,size*.5),w-8,white,500)
      v+=w
      if(look.dots&&i<list.length-1)label(p,'·',at(v),84,size,size*.4,white)
    })
  }
  // Gaebong (#18970), Oryu-dong (#18971), Onsu (#26100) and Wolgye (#25644).
  // Banghak (#18464) and Baebang (#19100, #31538) have loose blue letters.
  // Ssangyong (#19116) has blue letters on white louvres.
  function roofName(p:Ctx){
    if(s.code==='P171'){
      label(p,name+'(나사렛대)역',384,116,124,760,'#2a4678')
      label(p,'Ssangyong (Korea Nazarene Univ.) Station',384,216,46,760,'#2a4678',600)
      return
    }
    if(s.code==='115'||s.code==='P174'){
      label(p,name+'역',384,s.code==='115'?84:100,150,700,'#2650a0')
      if(s.code==='115')label(p,'(도봉구청)',384,182,50,500,'#2650a0')
      label(p,english(s)+' Station',384,s.code==='115'?244:222,52,680,'#2650a0',600)
      return
    }
    p.fillStyle='#d9dcdc';p.fillRect(0,0,768,288)
    // Uijeongbu (#18963) and Jemulpo (#24556) have blue letters on white louvres.
    const bare=s.code==='110'||s.code==='158',ink=bare?'#2b4f9c':white
    if(bare){p.fillStyle='#c3c8ca';for(let y=12;y<288;y+=24)p.fillRect(0,y,768,5)}
    else{p.fillStyle='#1b5fae';p.fillRect(9,9,750,270)}
    label(p,name+'역',384,112,bare?176:148,700,ink)
    label(p,english(s)+' Station',384,221,bare?56:44,650,ink,bare?700:500)
  }
  // Soyosan (#25122), Dongam (#24546) and Seokgye (#28298). The numbers of
  // the exits are left out.
  function line1Entrance(p:Ctx){
    p.fillStyle='#1c50a0';p.fillRect(0,0,1200,140)
    p.strokeStyle=white;p.lineWidth=4;p.beginPath();p.arc(270,70,44,0,Math.PI*2);p.stroke()
    label(p,s.code,270,72,s.code.length>3?27:38,76,white)
    label(p,name,470,72,82,270,white)
    label(p,english(s),760,76,44,280,white,500)
    label(p,'출입구',1080,58,36,170,white);label(p,'Entrance',1080,98,22,170,white,500)
  }
  function platform(p:Ctx,number:string,next:Stop|undefined,last:Stop,dir:number,mirror=false){
    if(line.code==='Kl'){
      // One slim black board says where to board, with the arrow towards the
      // doors: on the left in 964, on the mirror on its other face (965).
      p.fillStyle='#232427';p.fillRect(0,0,1280,256)
      p.save();p.scale(.62,1)
      const at=(x:number)=>mirror?2064-x:x
      horizontal(p,at(112),128,mirror?1:-1,118,white)
      badge(p,at(272),128,74,'UI','#8fc31f')
      const stops=next&&next.name!==last.name?mirror?[next,last]:[last,next]:[last]
      const w=stops.length>1?345:520,start=mirror?at(390+w*stops.length):390
      stops.forEach((stop,i)=>{
        const x=start+w*(i+.5)
        if(i){p.fillStyle=white;p.fillRect(start+w*i-3,62,6,128)}
        label(p,stop.name,x,96,92,w-44,white,600)
        label(p,english(stop),x,182,46,w-44,white,500)
      })
      label(p,'타는 곳',mirror?300:1420,130,124,380,white,600)
      label(p,'Tracks',mirror?610:1740,92,62,200,white,500)
      label(p,'乘车 のりば',mirror?610:1740,174,42,200,white,500)
      p.restore()
      return
    }
    if(gold){
      goldCase(p,1280)
      label(p,'타는 곳',196,128,92,300,white,600)
      label(p,'Tracks',420,96,44,130,white,500)
      label(p,'乘车  のりば',420,162,26,140,white,500)
      const stops=next&&next.name!==last.name?[next,last]:[last]
      stops.forEach((stop,i)=>{
        const x=stops.length>1?640+i*230:760
        label(p,stop.name,x,98,58,210,white)
        label(p,english(stop),x,166,26,210,white,500)
      })
      badge(p,1040,128,72,transfers.Km??'골드',white,ink)
      horizontal(p,1190,128,1,110,white)
      return
    }
    if(maglev){
      // Lit blue board with the mirror end of the line only, and no arrow at the
      // terminus itself: photos 1, 6257, 6509, 6514 and 43819.
      const airport=last.code==='101',end=last.code===s.code,x=end?640:mirror?760:480
      p.fillStyle='#1f5fd0';p.fillRect(0,0,1280,256)
      label(p,(airport?'인천국제공항':last.name)+(end?'(종착역)':''),x,84,104,820,white)
      p.fillStyle=white;p.fillRect(x-390,146,780,4);p.fillRect(x+150,146,4,72)
      label(p,(airport?'Incheon International Airport':english(last))+(end?' Terminal Station':''),x-122,192,46,510,white,500)
      label(p,(airport?'仁川國際空港':'龍遊')+(end?'終着驛':''),x+272,192,44,222,white,500)
      if(!end)horizontal(p,mirror?150:1130,128,mirror?-1:1,190,white)
      return
    }
    const seoulBound=s.code==='A11'||dir<0,here=line.stops.findIndex(stop=>stop.code===s.code)
    const ahead=arex&&!st.outside&&!airport?(seoulBound?['A05','A03','A01']:['A05','A07','A10'])
      .map(code=>line.stops.findIndex(stop=>stop.code===code))
      .filter(i=>i>=0&&(line.stops[0].code==='A01')===seoulBound?i<here&&i>=0:i>here).map(i=>line.stops[i]):[]
    if(airport||ahead.length||arex&&s.code==='A07'){
      // 202403 AREX Local Platform 1,2, Terminal 1, and A07 Geomam
      // Platform 2.JPG. These signs advertise the all-stop service.
      const towardsSeoul=s.code==='A11'||dir<0
      const hubs=ahead.length?ahead.map(stop=>[stop.name,english(stop)]):towardsSeoul?[
        ['김포공항',"Gimpo Int'l Airport"],['홍대입구','Hongik Univ.'],['서울역','Seoul Station']
      ]:airport?[['인천공항 2터미널',"Incheon Int'l Airport Terminal 2"]]:
        [['운서','Unseo'],['공항화물청사','Cargo Terminal'],['인천공항',"Incheon Int'l Airport"]]
      p.fillStyle='#252936';p.fillRect(0,0,1280,256)
      const w=887/hubs.length
      hubs.forEach(([ko,en],i)=>{
        const x=22+w*(i+.5)
        if(i){p.fillStyle='#b2b7bd';p.fillRect(20+w*i,62,3,128)}
        label(p,ko,x,94,60,w-27,white)
        label(p,en,x,169,31,w-23,white,500)
      })
      badge(p,1010,128,87,'일반열차','#10539a')
      p.strokeStyle=white;p.lineWidth=5;p.strokeRect(1125,54,124,123)
      label(p,number,1187,115,103,104,white)
      label(p,'타는 곳',1188,204,26,142,white)
      return
    }
    if(jayang||oksu3){
      p.fillStyle='#22252c';p.fillRect(0,0,1280,256)
      p.fillStyle=white;p.fillRect(10,10,1260,236)
      const atLeft=jayang
      const x=atLeft?137:1143,center=atLeft?757:523
      badge(p,x,128,101,jayang?'7':'3',jayang?'#697623':'#e46719')
      // Fixed wayfinding lists interchange hubs rather than the selected
      // train's short-working destination. Reverse for the other platform.
      const [ko,en]=jayang?dir===1?
        ['청담 · 고속터미널 · 가산디지털단지 · 석남','Cheongdam · Express Bus Terminal · Gasan Digital Complex · Seongnam']:
        ['건대입구 · 상봉 · 노원 · 장암','Konkuk Univ. · Sangbong · Nowon · Jangam']:
        dir===1?['압구정 · 교대 · 수서 · 오금','Apgujeong · Seoul Nat\'l Univ. of Education · Suseo · Ogeum']:
        ['금호 · 충무로 · 종로3가 · 대화','Geumho · Chungmuro · Jongno 3(sam)-ga · Daehwa']
      label(p,ko,center,97,75,937)
      label(p,'For '+en,center,180,41,942,ink,500)
      return
    }
    if(oksuRail){
      p.fillStyle='#0f4d8b';p.fillRect(0,0,1280,256)
      const hubs=dir===1?['응봉 · 왕십리 · 청량리','Eungbong · Wangsimni · Cheongnyangni']:
        ['한남 · 이촌 · 용산','Hannam · Ichon · Yongsan']
      label(p,hubs[0],467,92,81,849,white)
      label(p,hubs[1],467,176,42,849,white,500)
      p.strokeStyle=white;p.lineWidth=5;p.strokeRect(933,56,130,144)
      label(p,number,998,131,103,114,white)
      horizontal(p,1171,128,1,127,white)
      return
    }
    if(line.code==='K2'){
      // Jamsil, Seoul Institute 2016-CR-06-02, p. 29. Show the upcoming
      // interchange hubs on the circular line, even for a short working.
      const loop=line.stops.slice(0,-1)
      const hubs=['시청','왕십리','성수','건대입구','잠실','삼성','선릉','강남',
        '교대','사당','신림','신도림','당산','홍대입구','충정로']
      const index=loop.findIndex(stop=>stop.code===s.code)
      const stops=[]
      for(let i=1;i<loop.length&&stops.length<4;i++){
        const stop=loop[(index+i*dir+loop.length)%loop.length]
        if(hubs.includes(stop.name))stops.push(stop)
      }
      p.fillStyle='#27282d';p.fillRect(0,0,1280,256)
      badge(p,121,126,87,'2')
      label(p,dir>0?'내선순환':'외선순환',343,96,55,218,white)
      label(p,dir>0?'Inner Circle':'Outer Circle',343,160,30,211,white,500)
      p.fillStyle=white;p.fillRect(477,42,4,172)
      stops.forEach((stop,i)=>{
        const x=590+i*193
        label(p,stop.name,x,88,48,174,white)
        label(p,english(stop),x,148,24,175,white,500)
        label(p,stationReading(stop).split(' ')[0],x,185,26,173,white,500)
      })
      return
    }
    if(line.code==='K7'||line.code==='K8'){
      // Hanging boards of Lines 7 and 8 list the main stops ahead beside the
      // line badge. Dobongsan keeps the older white board with its yellow exit.
      const hubs=line.code==='K7'?['도봉산','노원','태릉입구','상봉','군자','건대입구','고속터미널','이수','대림','가산디지털단지','온수','부평구청']:
        ['별내','구리','천호','잠실','석촌','가락시장','복정']
      const index=line.stops.findIndex(stop=>stop.code===s.code)
      const ahead=dir>0?line.stops.slice(index+1):line.stops.slice(0,index).reverse()
      const end=ahead.at(-1)??s
      {
        const between=ahead.slice(0,-1),main=between.filter(stop=>hubs.includes(stop.name))
        const pick=main.length<3?between.slice(0,3):main.length<5?main:[0,1,2,3].map(i=>main[Math.round(i*(main.length-1)/3)])
        const stops=[...pick,end],white710=s.code==='710'
        let tone=white
        p.fillStyle=white710?'#f3f3f0':'#2b2a2c';p.fillRect(0,0,1280,256)
        if(white710){
          up(p,82,128,58,ink)
          p.fillStyle=yellow;p.fillRect(164,0,420,256)
          label(p,'나가는 곳',374,98,82,350)
          label(p,'Way Out      出口',374,184,36,330,ink,500)
          label(p,end.name,846,100,84,330)
          label(p,english(end),846,184,40,330,ink,500)
          badge(p,1166,128,82,displayLine(line.code).short)
          return
        }
        // The Bucheon and Byeollae extensions name the next stop and the
        // terminus beside a plain "tracks" title.
        const code=Number(s.code)
        if(line.code==='K7'?code>=751:code<=809){
          // Seongnam, photographs 1303 and 6350: trains end at this platform.
          if(s.code==='761'&&!ahead.length){
            label(p,'종 착 역',540,128,104,380,white)
            label(p,'Last station',862,100,48,250,white,500)
            label(p,'終着驛',862,162,38,250,white,500)
            return
          }
          badge(p,112,128,70,displayLine(line.code).short)
          const names=ahead.length<2?[end]:[ahead[0],end],w=560/names.length
          names.forEach((stop,i)=>{
            label(p,stop.name,212+w*(i+.5),102,72,w-24,white)
            label(p,english(stop),212+w*(i+.5),172,32,w-24,white,500)
          })
          label(p,'타는 곳',930,128,88,270,white)
          label(p,'Tracks',1160,98,46,180,white,500)
          label(p,'乘车  のりば',1160,160,32,190,white,500)
          return
        }
        // Most platforms still have the white board with a coloured end.
        // Dark ones were photographed at the stations listed here.
        const short=displayLine(line.code).short
        if(!['709','713','717','811','815','817','821'].includes(s.code)){
          p.fillStyle='#f1f1ee';p.fillRect(0,0,1280,256)
          p.fillStyle=line.color;p.fillRect(0,0,204,256)
          badge(p,102,128,80,short,white,line.color)
          tone=ink
        }else badge(p,112,128,76,short)
        // Longer names take a wider share of the board.
        const share=stops.map(stop=>Math.max(2.4,stop.name.length)+.9),unit=1040/share.reduce((sum,v)=>sum+v,0)
        let left=212
        stops.forEach((stop,i)=>{
          const w=share[i]*unit,x=left+w/2
          if(i)label(p,'·',left,98,60,24,tone)
          left+=w
          label(p,stop.name,x,100,68,w-26,tone)
          label(p,english(stop),x,172,34,w-22,tone,500)
        })
        return
      }
    }
    if(line.code==='Ki'){
      // Seohae Line hangers in Commons views of Choji, Seonbu and Dalmi: navy
      // panels with the line roundel, the next stop and the end of the line.
      p.fillStyle='#1c2550';p.fillRect(0,0,1280,256)
      badge(p,150,126,88,transfers[line.code]??displayLine(line.code).short)
      const names=next?next.name===last.name?[next]:[next,last]:[]
      if(!names.length){
        label(p,'내리는 곳',740,100,104,820,white)
        label(p,'Arrivals',740,192,46,820,white,500)
      }
      names.forEach((stop,i)=>{
        const x=names.length>1?500+i*470:740
        label(p,stop.name,x,100,104,440,white)
        label(p,english(stop),x,192,46,440,white,500)
      })
      return
    }
    const hubs=line.code.startsWith('K1')&&!rail?line1Hubs(s.code,dir):undefined
    if(hubs){
      // White lightboxes, and charcoal ones where the platform was rebuilt.
      // Both leave out the platform number.
      const lit=!renewed.has(s.code)&&s.code!=='132',hue=lit?ink:white
      p.fillStyle=lit?'#2a2c30':'#2c2e33';p.fillRect(0,0,1280,256)
      if(lit){p.fillStyle='#f5f5f3';p.fillRect(12,12,1256,232);p.fillStyle='#8b8d90';p.fillRect(236,12,3,232)}
      badge(p,126,128,lit?84:72,'1',lit?'#25408f':'#2f7fc4')
      const w=1000/hubs.length
      hubs.forEach((stop,i)=>{
        const x=258+w*(i+.5)
        if(i&&lit)label(p,'·',258+w*i,102,66,20,hue)
        label(p,stop.name,x,102,62,w-26,hue)
        label(p,english(stop),x,176,29,w-24,hue,500)
      })
      return
    }
    p.fillStyle=rail?blue:ink;p.fillRect(0,0,1280,256)
    p.fillStyle=white;p.fillRect(0,0,188,256)
    label(p,number,94,127,170,149)
    badge(p,292,120,75,transfers[line.code]??displayLine(line.code).short)
    const via=next&&next.name!==last.name
    label(p,(via?next.name+' · ':'')+last.name+' 방면',816,84,74,826,white)
    label(p,'For '+(via?english(next)+' & ':'')+english(last),816,176,41,827,white,500)
    p.fillStyle=rail?yellow:color;p.fillRect(188,243,1092,13)
  }
  // Fixed addresses stay on the panel when the service is express or turns
  // short. The screen-door header is viewed from inside the platform.
  const special=gangnam||kwangwoon||namwirye||suwon||geumjeong||guroStation||hongikRail
  const bare=line.code.startsWith('K2')&&s.code==='211'
  // Gyeongui-Jungang and Gyeongchun platforms above ground.
  const northRail=directional&&rail&&!!st.outside&&!special&&!seoulMetro&&!oksuRail&&/^K[cf]/.test(line.code)
  const flush=northRail?'pale':seoulMetro&&!jayang&&!special&&!bare&&doorHead(line.code,s.code)?.band===undefined?lintel(line.code,s.code):undefined
  // White names on a slate band, over every platform door of Line 6 and the
  // later doors of Line 5. Line 6 has no roundels, only a small orange mark.
  function slateHeader(p:Ctx,ground:number,side:number,prev?:Stop,next?:Stop){
    const six=line.code==='K6',faint='#b4b8be'
    p.fillStyle='#'+ground.toString(16).padStart(6,'0');p.fillRect(0,0,768,128)
    const caption=(stop:Stop,x:number,big:boolean,hue:string)=>{
      const size=big?35:23,width=big?150:84,half=Math.min(width,[...stop.name].length*size*.96)/2
      if(!six)badge(p,x-half-(big?28:17),big?54:58,big?21:13,stop.code,color)
      label(p,stop.name,x,big?54:58,size,width,hue)
      if(six){
        if(big)label(p,stop.code,x+half+17,44,14,30,hue,500)
        label(p,english(stop),x,big?82:77,big?17:12,big?150:96,hue,500)
        label(p,stationReading(stop).split(' ')[0],x,big?101:91,big?13:10,big?140:90,hue,500)
      }else{
        const at=x+half+(big?48:38)
        label(p,english(stop),at,big?46:53,big?14:10,big?84:62,hue,500)
        label(p,stationReading(stop),at,big?64:65,big?11:8,big?84:62,hue,500)
      }
    }
    caption(s,six?384:372,true,white)
    if(prev)caption(prev,384-side*(six?250:285)-(six?0:16),false,faint)
    if(next)caption(next,384+side*(six?250:285)-(six?0:16),false,white)
    if(!next)return
    if(!six)return horizontal(p,384+side*(side>0?152:140),57,side,25,white)
    p.save();p.translate(384+side*186,58);p.scale(side,1)
    p.fillStyle='#eba03a';p.fill(new Path2D('M-8 -9L8 0L-8 9Z'));p.restore()
  }
  function metroHeader(p:Ctx,side:number,prev?:Stop,next?:Stop){
    const strip=doorHead(line.code,s.code)
    if(strip?.band!==undefined)return slateHeader(p,strip.band,side,prev,next)
    const stripe=/^K[5-8]/.test(line.code)?0:117
    const tone=jayang?'#697623':color
    // Names are printed straight onto the lintel, which carries its own stripe.
    // Seongsu prints them in white on its bare metal head, and so do the grey
    // heads of the later screens.
    const plain=bare||flush==='grey'||doorFinish(line.code,s.code)?.plain===true,hue=plain?white:ink
    if(!flush){
      p.fillStyle=bare?'#74787b':plain?'#62676c':'#f4f4f2';p.fillRect(0,0,768,128)
      if(!plain&&strip?.stripe!==false){p.fillStyle=tone;p.fillRect(0,stripe,768,11)}
    }
    const y=stripe===0?69:59
    badge(p,274,y,jayang?22:20,s.code,tone)
    if(jayang){
      label(p,spaced,347,y-17,34,87)
      label(p,'(뚝섬한강공원)',347,y+18,16,98)
      label(p,'Jayang',455,y-16,17,95,hue,500)
      label(p,'(Ttukseom Hangang Park)',456,y+3,12,110,hue,500)
      label(p,extra,451,y+21,11,91,hue,500)
    }else if(name.length<=3){
      label(p,spaced,353,y+2,39,105,hue)
      label(p,english(s),459,y-12,19,110,hue,500)
      label(p,extra,460,y+13,15,113,hue,500)
    }else{
      label(p,name,403,y-15,36,208,hue)
      label(p,english(s),403,y+14,17,218,hue,500)
      label(p,extra,403,y+34,13,218,hue,500)
    }
    for(const [o,stop] of [[-side,prev],[side,next]] as const){
      if(!stop)continue
      const x=384+o*275
      badge(p,x-83,y,15,stop.code,tone)
      label(p,stop.name,x-27,y,23,73,hue)
      label(p,english(stop),x+57,y-9,13,84,hue,500)
      label(p,stationReading(stop),x+57,y+10,11,85,hue,500)
    }
    if(next)horizontal(p,side>0?536:231,y,side,29,hue)
  }
  function railHeader(p:Ctx,side:number,prev?:Stop,next?:Stop){
    // On the Gyeongui-Jungang and Gyeongchun lines the names are printed
    // straight onto the door head (4853, 4957, 5293, 7425). A red pilot lamp
    // sits under the station and a black arrow beyond the next stop.
    const north=northRail,centre=north?384:361,lead=north?-side:1
    if(north){
      p.fillStyle='#c23531';p.beginPath();p.roundRect(centre-46,113,92,11,5);p.fill()
    }else{
      p.fillStyle=oksuRail?'#b7dacb':'#e9e9e7';p.fillRect(0,0,768,128)
      p.fillStyle=color;p.fillRect(0,116,768,12)
    }
    function caption(stop:Stop,x:number,large=false){
      const hue=stop===prev?north?'#868b8b':'#747878':ink
      badge(p,x+lead*(large?92:70),49,large?24:18,stop.code)
      label(p,shortName(stop),x,49,large?45:32,large?114:88,hue)
      label(p,english(stop),x,79,17,153,hue,500)
      label(p,stationReading(stop).split(' ')[0],x,98,14,146,hue,500)
    }
    caption(s,centre,true)
    if(prev)caption(prev,centre-230*side)
    if(next){
      caption(next,centre+230*side)
      if(north)return horizontal(p,centre+314*side,49,side,34,ink)
      p.save();p.translate(384+side*344,54);p.scale(side,1)
      p.fillStyle='#e3b324';p.fill(new Path2D('M-15 -13L14 0L-15 13Z'));p.restore()
    }
  }
  function everlineHeader(p:Ctx,side:number,prev?:Stop,next?:Stop){
    p.fillStyle='#eef0ed';p.fillRect(0,0,768,128)
    p.fillStyle='#64b445';p.fillRect(0,112,768,16)
    p.fillStyle='#23272a';p.fillRect(278,26,212,56)
    label(p,'용인경전철',384,55,32,190,'#e2574b',600)
    for(const [station,o] of [[prev,-side],[next,side]] as const){
      if(!station)continue
      const x=384+o*(station===next?218:228),hue=station===next?ink:'#8a8f8d'
      label(p,station.name,x-22,43,station===next?40:32,142,hue)
      label(p,english(station),x-22,80,18,142,hue,500)
      badge(p,x+79,54,24,station.code,'#4fa73c')
    }
    if(next)horizontal(p,384+side*350,54,side,37,ink)
  }
  // Shinbundang and GTX-A print the names straight onto the pale door head,
  // with an arrow to the next stop and a red lamp in the middle.
  function printedHeader(p:Ctx,side:number,prev?:Stop,next?:Stop){
    const gtx=line.code.startsWith('Ko'),grey='#74787b'
    p.fillStyle=gtx?'#dddcd8':'#eceeed';p.fillRect(0,0,768,128)
    const caption=(stop:Stop,x:number,main:boolean,c:string)=>{
      const size=main?42:25,long=stop.name.length>4
      if(gtx)badge(p,x-(main?62:54)-(long?16:0),main?40:44,main?22:15,stop.code)
      else label(p,stop.code,x-(long?main?104:72:main?66:46),main?26:34,main?14:11,40,c,500)
      const at=x+(gtx?main?22:14:0)
      label(p,stop.name.length===2&&!gtx?stop.name.split('').join(' '):stop.name,at,main?38:44,size,main?178:118,c)
      label(p,english(stop),at,main?72:68,main?17:13,main?170:128,c,500)
      label(p,stationReading(stop),at,main?92:85,main?13:10,main?160:120,c,500)
    }
    caption(s,384,true,ink)
    if(prev)caption(prev,384-side*238,false,grey)
    if(next){
      caption(next,384+side*238,false,gtx?ink:'#2f5fae')
      horizontal(p,384+side*132,46,side,30,gtx?ink:'#c8313a')
    }
    p.fillStyle=gtx?'#c22a35':'#e0512f'
    p.beginPath();p.roundRect(384-44,109,88,11,5);p.fill()
  }
  // Incheon Line 2 (#7992), and Incheon Line 1 and the Seohae Line below
  // ground: three stations on a pale
  // sheet stuck to the cover over the doors. Hoods of 1999 carry the station
  // numbers (#589, #1973), those of 2009 an orange pointer (#2173), and the
  // sheets renewed in 2025 thin arrows (#975, #977, #980).
  function incheonHeader(p:Ctx,side:number,prev?:Stop,next?:Stop){
    const n=line.code!=='Ki'?Number(s.code.slice(1)):0,bare=n>132||n&&(n<110||n===120),grey='#868c90'
    p.fillStyle=line.code==='Ka'?'#dfe2e4':line.code==='Kb'?'#eff0ee':'#e9ebea';p.fillRect(0,0,768,128)
    const caption=(stop:Stop,x:number,size:number,c:string)=>{
      const main=stop===s,long=stop.name.length>4,wide=main?170:112
      const at=x+(bare?0:main?26:15)
      if(!bare)badge(p,at-(long?wide/2:stop.name.length*size*.5)-(main?34:22),main?50:54,main?27:15,stop.code)
      label(p,stop.name,at,main?42:48,size,wide,c)
      label(p,english(stop),at,main?75:73,main?16:12,wide,c,500)
      if(bare)label(p,stationReading(stop),at,main?96:89,main?13:10,wide,c,500)
    }
    caption(s,384,40,ink)
    if(n>200)label(p,s.code,384-(name.length>4?104:name.length*20+22),24,15,40,color,500)
    if(prev)caption(prev,384-side*250,24,grey)
    if(!next)return
    caption(next,384+side*250,n>200?36:27,n>132?ink:'#3d4448')
    if(n>132){
      p.save();p.translate(384+side*152,48);p.scale(side,1);p.fillStyle='#e5982c'
      p.fill(new Path2D('M-9 -9L10 0L-9 9Z'));p.restore()
    }else if(bare){
      horizontal(p,384+side*142,54,side,34,ink)
      if(prev)horizontal(p,384-side*146,56,side,26,grey)
    }else horizontal(p,384+side*354,54,side,30,ink)
  }
  function header(p:Ctx,side=1,prev?:Stop,next?:Stop){
    if((line.code==='Ka'||line.code==='Ki')&&!st.outside||line.code==='Kb')return incheonHeader(p,side,prev,next)
    if(everline)return everlineHeader(p,side,prev,next)
    if(gold)return goldHeader(p,side,prev,next)
    if(line.code==='Kg'||line.code.startsWith('Ko'))return printedHeader(p,side,prev,next)
    if(maglev){
      p.fillStyle='#b9bfc4';p.fillRect(0,0,768,128)
      p.fillStyle='#d2d6d9'
      for(let y=4;y<128;y+=12)p.fillRect(0,y,768,5)
      p.fillStyle='#3da5d6';p.fillRect(60,22,648,84)
      label(p,name,330,51,38,210,white)
      label(p,english(s),330,84,17,210,white,500)
      const to=next??prev
      if(!to)return
      label(p,to.name,384+side*165,52,27,140,white)
      label(p,english(to),384+side*165,82,14,150,white,500)
      horizontal(p,384+side*286,64,next?side:-side,42,white)
      return
    }
    if(uline){
      // Dark lettering straight on the white door head.
      const short=(stop:Stop)=>({U113:'의정부',U114:'시청',U117:'중앙'} as Record<string,string>)[stop.code]??stop.name
      p.fillStyle='#f3f4f3';p.fillRect(0,0,768,128)
      label(p,short(s),384,46,48,230)
      label(p,english(s),384,91,20,200,ink,500)
      for(const [stop,x] of [[prev,384-side*220],[next,384+side*220]] as const){
        if(!stop)continue
        label(p,short(stop),x,50,38,200,ink,500)
        label(p,english(stop),x,91,18,200,ink,500)
      }
      if(next)horizontal(p,384+side*346,50,side,38,ink)
      return
    }
    // Sinnae prints its own name alone, in white on the dark door head.
    if(line.code==='K6'&&s.code==='648'){
      p.fillStyle='#4b504c';p.fillRect(0,0,768,128)
      badge(p,232,64,34,s.code,color)
      label(p,s.name,346,64,66,150,white)
      label(p,s.en,508,44,34,150,white,500)
      label(p,stationReading(s),508,88,27,150,white,500)
      return
    }
    if(line.code==='Kl'){
      // Grey names either side of the station on the charcoal fascia, with a
      // small arrival screen (Samyang Sageori and Bukhansan Ui photographs).
      p.fillStyle='#3b4045';p.fillRect(0,0,768,128)
      p.fillStyle='#14171a';p.fillRect(side>0?196:432,14,140,86)
      p.fillStyle='#7fd06a';p.fillRect(side>0?196:432,92,140,4)
      const screen=side>0?266:502,centre=side>0?452:316
      if(next){
        const at=(stop:Stop)=>line.stops.findIndex(u=>u.code===stop.code)
        const last=at(next)>at(s)?line.stops[line.stops.length-1]:line.stops[0]
        label(p,last.name+'행',screen,42,24,126,'#9be27f')
        label(p,'다음 '+next.name,screen,70,17,126,'#e8d36a',500)
      }
      label(p,name,centre,46,38,200,'#eef0ee')
      label(p,english(s),centre,82,19,200,'#d3d6d5',500)
      for(const [station,x] of [[prev,384-side*286],[next,384+side*286]] as const){
        if(!station)continue
        const hue=station===next?'#d3d6d5':'#93989b'
        label(p,station.name,x,49,26,120,hue)
        label(p,english(station),x,78,14,126,hue,500)
      }
      p.fillStyle=color
      for(const x of [384-side*212,384+side*182]){
        p.save();p.translate(x,54);p.scale(side,1);p.fill(new Path2D('M-8 -11L9 0L-8 11Z'));p.restore()
      }
      return
    }
    // Directional door lintels include the adjacent station numbers.
    // Keep the fare gates and exit arrows on the suspended signs.
    if(hongikRail){
      p.fillStyle='#74716f';p.fillRect(0,0,768,128)
      p.fillStyle='#43a5a1';p.fillRect(0,116,768,12)
      badge(p,282,50,22,s.code,'#43a5a1')
      label(p,name,402,39,44,173,white)
      label(p,english(s),402,81,21,178,white,500)
      for(const [station,o] of [[prev,-side],[next,side]] as const){
        if(!station)continue
        const x=384+o*246,hue=station===next?white:'#a5a29f'
        badge(p,x-55,55,15,station.code,'#43a5a1')
        label(p,station.name,x+9,41,28,96,hue)
        label(p,english(station),x+9,75,17,103,hue,500)
      }
      if(next)horizontal(p,384+side*351,55,side,33,yellow)
      return
    }
    if(arex){
      // Commons: 20250702 공항철도 계양역 스크린도어 and AREX-A11
      // 20181120-175300. The terminal boards put the two names on
      // either side of a single arrow. No unused third panel.
      const terminal=s.code==='A11',blue=airport?'#1257ae':'#50a9d3'
      // Below ground the names stand on the grey head itself, in white between
      // two dark neighbours (#3622, #6152, #5475, #4167).
      if(st.outside){
        p.fillStyle='#7c8997';p.fillRect(0,0,768,128)
        p.fillStyle='#57badf';p.fillRect(0,114,768,14)
      }
      function caption(station:Stop,x:number,main=false){
        const t=station.code==='A10'?'1':station.code==='A11'?'2':undefined
        const ko=t?'인천공항 '+t+'터미널':station.name
        const en=t?"Incheon Int'l Airport Terminal "+t:english(station)
        const sub=t?'仁川国際空港 '+t+'ターミナル   仁川国际机场 '+t+'号航站楼':stationReading(station)
        const c=main?white:'#141c25'
        if(terminal){
          const right=x>384
          badge(p,x+(right?137:-137),62,31,station.code,blue)
          label(p,ko,x+(right?-37:37),36,34,242,c)
          label(p,en,x+(right?-37:37),72,22,242,c,500)
          label(p,sub,x+(right?-37:37),98,13,242,c,500)
        }else if(airport){
          const w=main?163:146
          badge(p,x-(main?95:91),59,main?24:20,station.code,blue)
          label(p,ko,x+22,34,main?28:23,w,c)
          label(p,en,x+22,66,17,w,c,500)
          label(p,sub,x+22,90,12,w,c,500)
        }else if(main&&ko.length>3){
          badge(p,x-102,60,25,station.code,blue)
          label(p,ko,x+15,30,30,169,c)
          label(p,en,x+15,65,19,171,c,500)
          label(p,sub.split(' ')[0],x+15,90,15,168,c,500)
        }else{
          badge(p,x-(main?102:80),60,main?25:20,station.code,blue)
          label(p,ko,x-(main?24:0),main?60:46,main?36:27,main?87:113,c)
          if(main){
            label(p,en,x+66,47,18,86,c)
            label(p,sub.split(' ')[0],x+66,73,16,85,c)
          }else label(p,en,x,76,15,116,c,500)
        }
      }
      const to=next?side:-side
      if(terminal){
        caption(s,384-to*195,true)
        const destination=next??prev
        if(destination)caption(destination,384+to*195)
        horizontal(p,384,63,to,44,ink)
      }else{
        caption(s,384,true)
        const gap=airport?258:241
        if(prev)caption(prev,384-side*gap)
        if(next)caption(next,384+side*gap)
        if(next)horizontal(p,384+side*(airport?131:359),59,side,25,ink)
      }
      return
    }
    // The two Guro branches have different lintels (Commons,
    // Korail-141-Guro-station-sign-20191023-175124 and -175142).
    // Suwon and Geumjeong use left badges on their light grey fascias.
    if(gangnam||kwangwoon||namwirye||suwon||geumjeong||guroStation){
      const rightBadge=kwangwoon||guroStation&&prev?.code!=='P142'&&next?.code!=='P142'
      const stripe=suwon?kh?'#2c62b4':'#e6a62d':geumjeong?'#52abc8':color
      p.fillStyle=gangnam?'#f2f3f1':'#e7e8e3';p.fillRect(0,0,768,128)
      if(!namwirye){p.fillStyle=stripe;p.fillRect(0,116,768,12)}
      badge(p,rightBadge?481:290,43,25,s.code,stripe,suwon&&!kh?ink:white)
      const middle=rightBadge?371:408
      label(p,name,middle,33,46,146)
      label(p,kwangwoon?'Kwangwoon Univ.':english(s),middle,72,21,170)
      label(p,extra,middle,96,16,175,ink,500)
      for(const [station,o] of [[prev,-side],[next,side]] as const){
        if(!station)continue
        const x=384+o*249,hue=station===next?ink:'#61656b'
        badge(p,x+(rightBadge?63:-63),53,18,station.code,stripe,suwon&&!kh?ink:white)
        label(p,station.name,x,48,30,86,hue)
        label(p,english(station),x,76,17,126,hue,600)
        label(p,readings[station.name]??'',x,96,13,134,hue,500)
      }
      if(next){
        p.save();p.translate(384+side*355,53);p.scale(side,1);p.fillStyle=geumjeong?'#dca339':ink
        p.fill(new Path2D(geumjeong?'M-15 -13L14 0L-15 13Z':'M-17 -3H6L-5 -15H4L19 0L4 15H-5L6 3H-17Z'));p.restore()
      }
      return
    }
    if(seoulMetro)return metroHeader(p,side,prev,next)
    if(directional)return railHeader(p,side,prev,next)
    p.fillStyle=rail?'#e7e8e3':ink;p.fillRect(0,0,768,128)
    if(rail){p.fillStyle=blue;p.fillRect(0,118,768,10)}
    badge(p,84,64,53)
    label(p,name,301,66,73,278,rail?ink:white)
    label(p,english(s),596,64,45,270,rail?ink:white,500)
  }
  return {flush,board,pillar,upright,exit,guide,roofName,line1Entrance,stationFace,entrance,suinGate,pylon,disc,header,platform,gangnamGuide,transferDown,directional,unseo}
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
