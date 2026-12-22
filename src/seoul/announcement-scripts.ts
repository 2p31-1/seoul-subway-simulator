import type {Simulation,EventName} from '../simulation.ts'
import {seoulLabel} from './stock.ts'
import {boardable} from './network.ts'

// In-game abridgements. Order and line exceptions follow sections 3.2–14 of
// https://www.namu.moe/w/안내방송/열차/대한민국/도시철도
// Trains, exits and onward connections come from the simulated journey.
// GTX-A follows section 6.1.1 of the page on all Korean trains. Pledges,
// advertisements and jingles are left out. Optional remarks and alternate
// station names are examples, not an inventory of current recordings.
type Pair=[ko:string,en:string]
type Stop=Simulation['target']['stop']
const withStation=(name:string)=>name.endsWith('역')?name:name+'역'
// Expand map abbreviations before both the destination and stop scripts
// reach an English synthesizer. Some engines spell out “Nat'l” literally.
const englishName=(name:string)=>name.replace(/Int['’]l/g,'International').replace(/Nat['’]l/g,'National')
  .replace('Incheon Airport Terminal','Incheon International Airport Terminal')
  .replace(/Univ\.(?=\s|$)/g,'University').replaceAll('·',', ')
const railTerminals=new Set(['서울역','용산','영등포','청량리','수원','광명','아산','평택지제','수서','상봉','행신'])
const regularTrains=new Set(['평택','천안','온양온천','안양'])
const aliases:Record<string,Pair>={
  'K1 역곡':['가톨릭대','Catholic University'],
  'K1 부천':['부천대','Bucheon University'],
  'K1 소사':['서울신대','Seoul Theological University'],
  'K1 신창':['순천향대','Soonchunhyang University'],
  'K1 쌍용':['나사렛대','Korea Nazarene University'],
  'Kf 별내':['삼육대학교','Sahmyook University'],
  'K4 총신대입구':['이수','Isu'],
  'K2 성수':['무신사','MUSINSA'],
  'K5 강동':['강동성심병원','Kangdong Sacred Heart Hospital'],
  'Kl 북한산우이':['도선사입구','Doseonsa'],
  'Kn 대방':['성애병원','Seongae Hospital']
}

// Prefer the scheduled operator on shared lines. The selectable 51xx
// vehicles are former KORAIL 5000-series units, not Seoul Metro stock.
function isKorail(sim:Simulation){
  const {line,train}=sim.plan
  if(!/^K[134]/.test(line.code))return /^K[cdfhi]/.test(line.code)
  const operator=train?.number?.match(/^([KS])\d+$/i)?.[1]
  if(operator)return operator.toUpperCase()==='K'
  const series=line.train?.series
  if(series)return /^(31[129]|341)000$/.test(series)||series==='5000'
  return line.code.startsWith('K1')
}
function express(sim:Simulation){
  const {line,train}=sim.plan
  const type=train?.type??''
  return line.code==='K9X'||!type.startsWith('일반')&&/급행|특급/.test(type)
}

// Only name the other service before the fork, never after the merge.
function connection(sim:Simulation):Pair|undefined{
  const key=sim.plan.line.code,name=sim.target.stop.name
  if(sim.target===sim.final&&key!=='K2')return
  if(sim.course.dir===1){
    if(key.startsWith('K1')){
      if(name==='구로')return key==='K1'?['수원','Suwon']:['인천','Incheon']
      if(name==='금천구청')return key==='K1G'?['수원','Suwon']:['광명','Gwangmyeong']
      if(name==='병점')return key==='K1D'?['천안','Cheonan']:['서동탄','Seodongtan']
    }
    if(key.startsWith('K5')&&name==='강동')return key==='K5M'?['하남검단산','Hanam Geomdansan']:['마천','Macheon']
    if(key.startsWith('Kc')&&name==='가좌')return key==='KcS'?['용산','Yongsan']:['서울역','Seoul Station']
    if(key==='K6'&&name==='응암')return ['역촌, 불광','Yeokchon or Bulgwang']
  }
  if(key==='K2'&&name==='성수')return ['신설동','Sinseol-dong']
  if(key==='K2'&&name==='신도림')return ['까치산','Kkachisan']
}
function joinEnglish(names:string[]){
  return names.length>1?names.slice(0,-1).join(', ')+' or '+names.at(-1):names[0]
}
function lineName(code:string,brief:boolean):Pair{
  const {name,en}=seoulLabel(code)
  const number=brief?'Line ':'Line number '
  if(en.startsWith('Line '))return [name,en.replace('Line ',number)]
  if(en.startsWith('Incheon '))return ['인천 지하철 '+name.slice(2),'Incheon '+number+en.at(-1)]
  return [name,name.endsWith('선')?'the '+en+' Line':en]
}

// Said before the destination at the first station.
function greeting(base:string,korail:boolean){
  if(korail)return '고객 여러분, 안녕하십니까? '
  if(/^K[1-8]/.test(base))return '오늘도 서울교통공사를 이용해 주셔서 감사합니다. '
  switch(base){
    case 'K9':return '고객 여러분 안녕하십니까? 오늘도 저희 메트로 9호선을 이용해 주셔서 고맙습니다. '
    case 'Ke':return '오늘도 공항철도를 이용해 주셔서 고맙습니다. '
    case 'Ko':return '오늘도 GTX-A를 이용해 주셔서 감사합니다. '
    case 'Ka':return '승객 여러분, 오늘도 인천 지하철을 이용해 주셔서 감사합니다. '
    case 'Kb':return '오늘도 인천 지하철을 이용해 주셔서 감사합니다. '
  }
  return ''
}
// Stations or towns named on the way, with the station that stands for each.
const ways:Record<string,[string,string][]>={
  Ka:[['인천시청','인천시청'],['부평','부평'],['계양','계양']],
  Kb:[['인천시청','인천시청'],['주안','주안'],['석남','석남'],['검암','검암']]
}
/** `A, B를 경유하는 `, only of what still lies ahead. */
function via(sim:Simulation,base:string){
  if(base==='Km')return sim.course.dir===1?'김포한강신도시, 사우, 고촌을 경유하는 ':'고촌, 사우(김포시청), 김포한강신도시를 경유하는 '
  const names=(ways[base]??[]).map(([name,at])=>({name,index:sim.course.stations.findIndex(s=>s.stop.name===at)}))
    .filter(s=>s.index>sim.current.index&&s.index<sim.final.index).sort((a,b)=>a.index-b.index).map(s=>s.name)
  if(!names.length)return ''
  // Each of them ends in a consonant.
  return names.join(', ')+'을 경유하는 '
}
/** `A, B역에만 정차하며, C역부터 D역까지는 모든 역에 정차합니다.` for the
 * stops after the first, or nothing if the train skips none. */
function served(sim:Simulation):string{
  const ahead=sim.calls.filter(s=>s.index>sim.current.index)
  // The end of the line where it stops everywhere, of three or more.
  let all=ahead.length-1
  while(all>0&&ahead[all-1].index===ahead[all].index-1)all--
  if(ahead.length-all<3)all=ahead.length
  if(!all)return ''
  const only=ahead.slice(0,all).map(s=>s.stop.name)
  const start=only.slice(0,-1).join(', ')+(only.length>1?', ':'')+withStation(only.at(-1)!)+'에만 정차'
  return start+(all<ahead.length?'하며, '+withStation(ahead[all].stop.name)+'부터 '+withStation(ahead.at(-1)!.stop.name)+'까지는 모든 역에 정차합니다.':'합니다.')
}
/** Seconds until the next message is due, about 25 s before the next stop. */
function room(sim:Simulation){return (sim.target.d-sim.current.d)/15-25}
/** Whether a voice can read both languages by then. */
function fits(sim:Simulation,[ko,en]:Pair){return ko.length/7+en.length/15<=room(sim)}

function departure(sim:Simulation,korail:boolean,brief:boolean):Pair{
  const first=sim.current===sim.calls[0]
  const short=destinationOf(sim,korail,brief,first)
  if(!first||brief||!short[0])return short
  const hello=greeting(sim.plan.line.code.slice(0,2),korail)
  if(korail&&express(sim)){
    const stops=served(sim)
    if(stops){
      const special=sim.plan.train?.type?.includes('특급')
      const {name}=sim.final.stop,dest=englishName(sim.final.stop.en),next=sim.target.stop
      const kind=expressName(sim)
      const long:Pair=[hello+'우리 열차는 '+name+', '+name+' 가는 '+(special?'특급':'급행')+' 열차로, '+stops+' 다음 정차할 역은 '+withStation(next.name)+'입니다.',
        'This '+kind+' train is bound for '+dest+', '+dest+'. The train skips some stations. Please check your destination. The next stop is '+englishName(next.en)+'. Thank you.']
      if(fits(sim,long))return long
    }
  }
  const long:Pair=[hello+short[0],short[1]]
  return fits(sim,long)?long:short
}
function expressName(sim:Simulation){
  if(sim.plan.train?.type?.includes('특급'))return 'limited express'
  return sim.plan.line.code.startsWith('Kf')?'rapid':'express'
}
function destinationOf(sim:Simulation,korail:boolean,brief:boolean,first:boolean):Pair{
  const key=sim.plan.line.code,base=key.slice(0,2)
  const fast=express(sim),special=sim.plan.train?.type?.includes('특급')
  const {name}=sim.final.stop,dest=englishName(sim.final.stop.en)
  const next=sim.target.stop
  if(fast&&korail){
    return ['우리 열차는 '+name+' 가는 '+(special?'특급':'급행')+' 열차로, 다음 정차 역은 '+withStation(next.name)+'입니다.',
      'This '+expressName(sim)+' train is bound for '+dest+'. The next stop is '+englishName(next.en)+'.']
  }
  if(base==='Kj'){
    if(next.name==='회룡'&&!brief)return ['다음 역은 1호선 열차로 갈아타실 수 있는 회룡역입니다.',
      'The next stop is '+englishName(next.en)+'. Customers taking the train on Line 1, please use the station transfer.']
    return ['다음 역은 '+withStation(next.name)+'입니다.','The next stop is '+englishName(next.en)+'.']
  }
  if(base==='Kk'&&!brief)return ['손잡이를 꼭 잡아주시기 바랍니다. 다음 역은 '+withStation(next.name)+'입니다.',
    'Please hold your handle firmly while standing. The next stop is '+englishName(next.en)+' station.']
  // The southern part of GTX-A names the next station and its doors.
  if(base==='Ko'&&!first&&!brief&&!northern(next.name)){
    const left=sim.course.doorSide(sim.target)<0
    return ['다음 역은 '+next.name+', '+withStation(next.name)+'입니다. 내리실 문은 '+(left?'왼쪽':'오른쪽')+'입니다.',
      'The next station is '+gtxName(next)+'. The doors are on your '+(left?'left.':'right.')]
  }
  // Trains around the circle of Line 2 say nothing.
  if(!first||key==='K2')return ['','']
  if(base==='Ke'){
    const direct=sim.plan.line.train?.code==='KeX'||sim.plan.train?.type==='직통'
    return ['이 열차는 '+name+'행 '+(direct?'직통':'일반')+'열차입니다.',
      'This train is an '+(direct?'express':'all-stop')+' train bound for '+dest+'. Thank you.']
  }
  const repeat=!brief&&(korail||/^K[1-9abmo]/.test(base))
  const names=(repeat?name+', ':'')+name+(key==='Kg'&&name==='광교'&&!brief?', 경기대':'')
  const en=dest+(repeat?', '+dest:'')+(base==='Kg'?' Station.':'.')
  if(base==='K9')return ['이 열차는 '+names+'행 '+(fast?'급행':'일반')+' 열차입니다.',
    'This is the '+(fast?'express':'all-stop')+' train bound for '+en+' Thank you for using the metro 9.']
  if(key==='K6'&&sim.course.dir<0&&name==='응암')return ['우리 열차는 응암순환, 응암순환 열차입니다.','This train is bound for Eungam Loop, Eungam Loop. Thank you.']
  // No English on GTX-A.
  if(base==='Ko')return ['우리 열차는 '+names+'행 열차입니다.','']
  // KORAIL says “가는 열차”, the others “행 열차”.
  const ko=names+(korail?' 가는 ':'행 ')
  const thanks=(base==='Kg'&&name==='신사'?' Please get on the train.':'')+(korail||/^K[1-8abg]/.test(base)?' Thank you.':'')
  return [(korail||/^K[1-8]/.test(base)?'우리':'이')+' 열차는 '+(brief?'':via(sim,base))+ko+'열차입니다.',
    'This train is '+(/^K[ablm]/.test(base)?'for ':'bound for ')+en+thanks]
}
/** GTX-A between 운정중앙 and 서울역 has other scripts than south of it. */
const northern=(name:string)=>['운정중앙','킨텍스','대곡','창릉','연신내','서울역'].includes(name)
function gtxName(stop:Stop){
  const en=englishName(stop.en)
  return / Station$/.test(en)?en.replace(/ Station$/,'')+', '+en:en+', '+en+' station'
}

// Some 5–8 stations retain direction-first guidance. The converse applies
// to selected Line 1 and 4 recordings revised since December 2024.
const postTransfer:Record<string,string[]>={
  K5:['까치산','신길','여의도','을지로4가','청구','군자','올림픽공원'],
  K6:['불광','디지털미디어시티'],
  K7:['온수','대림','보라매','이수','논현','도봉산','군자','노원'],
  K8:['구리','잠실','석촌']
}
function transferFirst(base:string,name:string){
  if(base==='K1')return ['회기','청량리','서울역','부평'].includes(name)
  if(base==='K4')return ['창동','삼각지'].includes(name)
  return base==='Kl'||!!postTransfer[base]&&!postTransfer[base].includes(name)
}
// Selected direction examples only. Avoid guessing branches where the
// announced destinations are not known or several routes are offered.
const directions:Record<string,string>={
  'K1 용산':'문산, 왕십리, 덕소, 용문','K1 시청':'신촌, 성수','K1 신도림':'신촌, 잠실, 까치산','K2 교대':'대화, 구파발, 오금',
  'K2 사당':'진접, 오이도','K2 잠실':'별내, 가락시장, 모란','K3 교대':'잠실, 사당, 신도림',
  'K4 사당':'잠실, 신도림','K4 금정':'천안, 구로, 청량리',
  'K5 신길':'천안, 인천, 의정부','K5 군자':'석남, 장암','K6 불광':'대화, 오금',
  'K7 노원':'진접, 오이도','K7 이수':'진접, 오이도','K7 온수':'인천, 의정부',
  'K8 잠실':'성수, 신도림','K8 구리':'문산, 용문','K8 석촌':'개화, 중앙보훈병원',
  'Kn 샛강':'개화, 중앙보훈병원','Kn 신림':'잠실, 신도림','Kn 보라매':'석남, 장암'
}
function terminalDoor(base:string,name:string,korail:boolean){
  if(korail||base==='K9'||base==='K8'&&['별내','모란'].includes(name))return false
  if(/^K[1-4]/.test(base))return ['신설동','독립문','약수','압구정','도곡'].includes(name)
  return true
}
function stationName(base:string,stop:Stop,korail:boolean):Pair{
  const {name}=stop,en=englishName(stop.en)
  const otherOperator=base==='K1'&&!korail||base==='K4'&&korail
  const alt=otherOperator?undefined:aliases[base+' '+name]
  const second=base==='K1'&&name==='서울역'?'지하 서울역':withStation(alt?.[0]??name)
  const ko=/^K[jp]/.test(base)?withStation(name):name+', '+second
  if(base==='Kk'||base==='Kg')return [ko,en+' Station']
  if(base==='Ko')return [ko,gtxName(stop)]
  if(name==='서울역')return [ko,'Seoul, Seoul Station']
  if(/^K[jnp]/.test(base))return [ko,en+(alt?', '+alt[1]:'')]
  return [ko,en+', '+(alt?.[1]??en)]
}

function closing(sim:Simulation,korail:boolean,brief:boolean):Pair{
  const base=sim.plan.line.code.slice(0,2)
  if(base==='Kj')return ['안전문이 닫힙니다.','']
  if(brief||korail)return ['출입문 닫습니다.','']
  if(base==='Ke')return ['열차가 곧 출발합니다. 출입문 닫습니다.','Train is ready to depart. The doors are closing.']
  if(base==='Kk')return ['출입문이 닫힙니다. 물러서 주시기 바랍니다.','The doors are closing. Please stand clear.']
  if(base==='Kn')return ['열차 곧 출발합니다. 출입문 닫습니다. 출입문 닫습니다.','']
  if(base==='Ko')return ['출입문이 닫힙니다. 문에서 물러나 주시기 바랍니다. 출입문이 닫힙니다.','']
  if(base==='K9'&&Number(sim.plan.line.train?.number)<=9036)return ['열차 출입문 닫습니다. 출입문 닫습니다.','The doors are closing.']
  if(/^K[1-9abl]/.test(base))return ['출입문 닫습니다. 출입문 닫습니다.','']
  return ['출입문이 닫힙니다.','']
}

function destination(stop:Stop,base:string,korail:boolean,terminal:boolean,lead:string,left:boolean):Pair{
  const {name}=stop,[station,english]=stationName(base,stop,korail)
  const last=korail||/^K[5-8lm]/.test(base)&&name!=='별내'||['동묘앞','양주'].includes(name)
  const prefix=/^K[1-8o]/.test(base)||korail?'우리 열차의 ':base==='Kl'||base==='Kk'&&name.startsWith('전대')?'':'이 열차의 '
  const north=base==='Ko'&&northern(name)
  const description=terminal&&north?'':terminal?prefix+(last?'마지막 역인 ':'종착역인 '):lead
  let ko='이번 역은 '+description+station+'입니다.'
  let en=(base==='Kk'?'Now arriving at ':base==='Ko'&&!(northern(name)&&(terminal||stop.transfers?.length))?'This station is ':'This stop is ')+english+'.'
  if(korail){
    const number=stop.code.split('-').map(part=>part.split('').join(' ')).join(' dash ')
    if(!terminal&&base==='Ki'&&/^S(1[7-9]|2[0-7])$/.test(stop.code)){
      en='This station number is '+number+', '+english+'.'
    }else en+=' The station number is '+number+'.'
  }
  if(terminal&&!north)en+=korail||base==='K9'||!last&&base!=='K4'&&base!=='Ke'?' The last station.':' This is the last station.'
  if(base!=='Kj'&&(!terminal||terminalDoor(base,name,korail))){
    ko+=' 내리실 문은 '+(left?'왼쪽':'오른쪽')+'입니다.'
    const exit=base==='Ko'&&northern(name)&&(terminal||stop.transfers?.length)?'The doors will open on your ':base==='K9'||base==='Kk'?'You may exit on the ':/^K[abm]/.test(base)?'The exit doors are on your ':'The doors are on your '
    en+=' '+exit+(left?'left.':'right.')
  }
  return [ko,en]
}

function approach(sim:Simulation,rate:number,korail:boolean){
  const key=sim.plan.line.code,base=key.slice(0,2)
  const {stop}=sim.target,{name}=stop
  const terminal=sim.target===sim.final&&key!=='K2'
  const left=sim.course.doorSide(sim.target)<0
  const lines=(stop.transfers??[]).map(code=>lineName(code,rate>=2))
  const branch=connection(sim)
  const services=lines.map(([ko])=>ko),english=lines.map(([,en])=>en)
  // Intercity trains at KORAIL stations, announced in a sentence of their own.
  const trains:string[]=[],trainsEn:string[]=[]
  if(korail){
    if(railTerminals.has(name)){
      const srt=name==='수서'||name==='평택지제'
      trains.push(srt?'SRT':'KTX')
      trainsEn.push(srt?'S R T':'K T X')
    }
    if(regularTrains.has(name)||base==='Kc'&&name==='양평'){
      trains.push('일반열차')
      trainsEn.push('other rail services')
    }
  }
  const transfer=!!(services.length||trains.length||branch)
  // A grade change alone on Line 9 carries no cross-line transfer music.
  const fast=base==='K9'&&express(sim)
  const change=base==='K9'&&boardable('K9X',name)&&(terminal?fast&&name==='김포공항':name!=='김포공항'||sim.course.dir===1)
  const grade=fast?'일반열차':'급행열차'
  if(change)english.push('the '+(fast?'all-stop':'express')+' train'+(lines.length?' of Line number 9':''))
  if(rate>=2){
    services.push(...trains)
    english.push(...trainsEn)
    // Keep the exit even at a terminus in fast mode and fallback captions.
    let ko=(terminal?'종착역, ':'')+withStation(name)+'입니다. '+(rate>=4?'':'내리실 문은 ')+(left?'왼쪽':'오른쪽')+'입니다.'
    let en=(terminal?'Last stop, ':'')+englishName(stop.en)+'. Exit '+(left?'left.':'right.')
    if(change)services.unshift(grade)
    if(branch){
      services.push(branch[0]+' 방면')
      english.push('trains for '+branch[1])
    }
    if(services.length){
      ko+=' '+services.join(', ')+' 환승입니다.'
      en+=' Transfer to '+joinEnglish(english)+'.'
    }
    return {ko,en,transfer,korail}
  }
  const route=services.join(', ')
  const early=!korail&&!terminal&&route&&transferFirst(base,name)
  const lead=early?route+' 열차로 갈아타실 수 있는 ':
    !korail&&['K2 잠실새내','K5 여의나루','K7 자양'].includes(base+' '+name)?'한강버스를 이용하실 수 있는 ':''
  let [ko,en]=destination(stop,base,korail,terminal,lead,left)
  // GTX-A names no transfers at a terminus.
  const gtx=base==='Ko'&&terminal
  if(route&&!early&&!gtx||change){
    const particle=/(선|인|철)$/.test(route)?'으로':'로'
    const direction=directions[base+' '+name]
    if(korail){
      ko+=' '+route+particle+' 갈아타실 고객께서는 이번 역에서 내리시기 바랍니다.'
    }else if(base==='K9'){
      const local=(terminal?'개화 방면 ':'')+'9호선 '+grade
      ko+=change&&route?' 계속해서 이번 역에서 '+local+'를 이용하실 고객과 '+route+particle+' 환승하실 고객께서는 열차를 갈아타시기 바랍니다.':
        change?' 계속해서 '+local+'를 이용하실 고객께서는 이번 역에서 열차를 갈아타시기 바랍니다.':
        ' '+route+particle+' 환승하실 고객께서는 이번 역에서 열차를 갈아타시기 바랍니다.'
    }else if(base==='Ko'){
      ko+=' '+route+(northern(name)?particle+' 갈아타실 분은 이번 역에서 하차하시기 바랍니다.':
        ' 열차를 이용하실 고객께서는 이번 역에서 갈아타시기 바랍니다.')
    }else if(base==='Ke'){
      ko+=' '+route+(/(선|인|철)$/.test(route)?'을':'를')+' 이용하실 고객께서는 이번 역에서 갈아타시기 바랍니다.'
    }else if(base==='K5'&&name==='까치산'){
      ko+=' 양천구청, 신도림 방면은 2호선 지선 열차로 갈아타시기 바랍니다.'
    }else{
      ko+=' '+(direction?direction+' 방면은 ':'이번 역에서 ')+route+particle+' 갈아타시기 바랍니다.'
    }
  }
  if(trains.length){
    const fast=/KTX|SRT/.test(trains[0])
    ko+=' '+(fast?'빠르고 편안한 ':'')+trains.join('와 ')+'를 이용하실 고객께서는 이번 역에서 내리시기 바랍니다.'
  }
  if(english.length&&!gtx)en+=' You can transfer to '+joinEnglish(english)+'.'+(base==='Ko'&&northern(name)?' Thank you.':'')
  if(trainsEn.length)en+=' You can '+(english.length?'also ':'')+'transfer to '+(/K T X|S R T/.test(trainsEn[0])?'the fast and convenient ':'')+joinEnglish(trainsEn)+'.'
  if(branch){
    if(/^K[1c6]/.test(key)){
      const extra=key==='K1'&&name==='구로'?'서동탄, 신창, ':key==='K1D'&&name==='병점'?'신창, ':''
      ko+=' '+extra+branch[0]+' 방면으로 가실 고객께서는 이번 역에서 열차를 갈아타시기 바랍니다.'
    }
    else ko+=' '+(name==='성수'?'1호선이나 우이신설선을 이용하실 고객께서는 ':'')+branch[0]+'행 열차로 갈아타시기 바랍니다.'
    if(name==='성수')en+=' Take the Line number 2 branch to Sinseol-dong for Line number 1 or the Ui–Sinseol Line.'
    else en+=' You can transfer for '+branch[1]+'.'
  }
  // A passing station has no arrival message of its own. At the preceding
  // call preview the next *scheduled* stop, even on an irregular express.
  if(korail&&!terminal&&express(sim)){
    const next=sim.calls.find(s=>s.index>sim.target.index)
    if(next&&next.index>sim.target.index+1){
      ko+=' 다음 정차역은 '+withStation(next.stop.name)+'입니다.'
      en+=' The next stop is '+englishName(next.stop.en)+'.'
    }
  }
  if(base==='Kk'||korail&&base==='K4'&&name==='충무로'){
    ko+=' 내리실 때 승강장과 열차 사이를 조심하십시오.'
    en+=' Please watch your step.'
  }
  if(terminal){
    if(base==='Kc'&&name==='문산'&&key!=='KcN')ko+=' 임진강행 열차는 운행 시간을 확인해 주십시오.'
    if(base==='Kd'&&name==='고색'&&sim.course.dir===1){
      ko+=' 인천 방면은 이번 역에서 열차를 갈아타십시오.'
      en+=' Please change here for Incheon.'
    }
    const north=base==='Ko'&&northern(name)
    const [bye,byeEn]=korail?['',' Thank you.']:north?northernFarewell:farewell(base)
    ko+=bye
    en+=byeEn
  }
  return {ko,en,transfer,korail}
}

// The closing words at a terminus. KORAIL dropped the reminder about
// belongings. Lines without a source keep a short generic reminder.
const northernFarewell:Pair=[' 내리실 때는 두고 내리는 물건이 없는지 다시 한 번 살펴보시기 바랍니다.',
  ' Please ensure you take all your belongings with you when you leave the train.']
const belongings=' Please make sure you have all your belongings with you when you leave the train.'
function farewell(base:string):Pair{
  if(/^K[1-8]/.test(base))return [' 내리실 때에는 차 안에 두고 내리는 물건이 없는지 다시 한번 살펴보시기 바랍니다. 안녕히 가십시오. 고맙습니다.',belongings+' Thank you.']
  switch(base){
    case 'K9':return [' 내리실 때에는 차 안에 두고 내리는 물건이 없는지 다시 한 번 살펴보시기 바랍니다. 오늘도 저희 메트로 9호선을 이용해 주셔서 고맙습니다. 안녕히 가십시오.',belongings+' Thank you for using the metro 9.']
    case 'Ke':return [' 내리실 때는 두고 내리는 물건이 없는지 다시 한번 살펴보시기 바랍니다. 안녕히 가십시오.',' Thank you.']
    case 'Kg':return [' 내리실 때에는 잊으신 물건이 없는지 다시 한번 확인해 주시기 바랍니다. 감사합니다.',' Please remember to bring your belongings with you. Thank you.']
    case 'Kl':return [' 내리실 때에는 두고 내리는 물건이 없는지 다시 한번 확인하시기 바랍니다. 오늘도 우리 우이신설도시철도를 이용해 주셔서 고맙습니다. 안녕히 가십시오.','']
    case 'Kn':return [' 내리실 때에는 차 안에 두고 내리는 물건이 없는지 다시 한번 살펴보시기 바랍니다. 오늘도 저희 신림선을 이용하여 주셔서 감사합니다. 안녕히 가십시오.',' When you get off, please check again if there is anything left behind in the car. Thank you.']
    case 'Ka':case 'Kb':return [' 내리실 때에는 차 안에 물건을 두고 내리지 않도록 다시 한번 살펴보시기 바랍니다. 오늘도 인천 지하철을 이용해 주셔서 감사합니다. 안녕히 가십시오.',' Thank you.']
    case 'Km':return [' 내리실 때에는 차 안에 두고 내리는 물건이 없는지 다시 한 번 살펴보시기 바랍니다. 오늘도 김포 골드라인을 이용해 주셔서 대단히 고맙습니다. 안녕히 가십시오.',' Thank you.']
    case 'Ko':return [' 내리실 때는 두고 내리는 물건이 없는지 다시 한 번 살펴보시기 바랍니다. 오늘도 GTX-A를 이용해주셔서 고맙습니다. 안녕히 가십시오.',belongings+' Thank you.']
  }
  return [' 내리실 때 소지품을 확인해 주십시오. 고맙습니다.',' Please check your belongings. Thank you.']
}

export function bulletin(name:EventName,sim:Simulation,rate=1){
  const korail=isKorail(sim)
  if(name==='approach')return approach(sim,rate,korail)
  const [ko,en]=name==='close'?closing(sim,korail,rate>=2):
    name==='depart'?departure(sim,korail,rate>=2):['','']
  return {ko,en,transfer:false,korail}
}
