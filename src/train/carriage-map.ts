import type {Network} from '../lines.ts'
import {seoulLabel,stock} from '../seoul/stock.ts'
import {boardable} from '../seoul/network.ts'
import {interchange,stripPositions} from './carriage-diagram.ts'
import type {StopLabel} from './printing.ts'

// Keep the existing portrait labels and line 2 fleet-number UVs intact.
// The long route strip has a separate row at its installed aspect ratio.
export const stripHeight=396
export const atlasHeight=4096

type Ctx=CanvasRenderingContext2D
type Point=[number,number]
type Row=readonly StopLabel[]
const ink='#202730',paper='#fafaf8'
const colour=(key:string)=>stock[key.slice(0,2)]?.[2]??'#253944'
const isKorail=(key:string)=>/^K[1cdfhi]/.test(key)

// The printed map survives reversals, skips and short workings. Never draw
// through a branch by concatenating the booked train's calling points.
export function printedRoutes(code:string,stops:Row,network?:Network){
  const line=code.slice(0,2)
  const route=(key:string):Row=>network?.[key]?.stops??(key===code?stops:[])
  let main=route(line)
  if(!main.length)main=stops
  const branches:StopLabel[][]=[]
  function branch(key:string,name:string,back=false){
    const row=route(key)
    if(row===main)return
    const index=row.findIndex(stop=>stop.name===name)
    if(index<0||!main.some(stop=>stop.name===name))return
    const part=back?row.slice(0,index+1).reverse():row.slice(index)
    if(part.length>1)branches.push([...part])
  }
  if(line==='K1'){
    branch('K1S','구로')
    for(const [key,junction] of [['K1D','병점'],['K1G','금천구청']]){
      const last=route(key).at(-1)
      const start=branches[0]?.find(s=>s.name===junction)
      if(start&&last)branches.push([start,last])
    }
  }else if(line==='K2'){
    branch('K2S','성수')
    branch('K2D','신도림')
  }else if(line==='K5')branch('K5M','강동')
  else if(line==='Kc'){
    branch('KcS','가좌')
    const border=route('KcN'),tour=route('KcD')
    if(border[0]?.name===main[0]?.name&&border.length)
      main=[...(tour[0]?.name===border.at(-1)?.name?tour.slice(1).reverse():[]),...border.slice(1).reverse(),...main]
  }else if(line==='Kf')branch('KfG','상봉',true)
  else if(line==='Kj'&&route('KjD').length)main=route('KjD')
  else if(line==='Ko'&&code==='KoS')main=stops

  const stations=new Map<string,Set<string>>()
  for(const [key,other] of Object.entries(network??{})){
    const variant=key.slice(0,2)
    if(variant===line||variant==='Kp'||key==='K9X')continue
    for(const s of other.stops){
      const id=interchange(key,s.name)
      if(!stations.has(id))stations.set(id,new Set())
      stations.get(id)!.add(variant)
    }
  }
  function stopsWithLinks(row:Row){
    return row.map(s=>{
      const links=new Set(stations.get(interchange(line,s.name)))
      for(const c of s.transfers??[]){
        const group=c.slice(0,2)
        if(group!==line&&group!=='Kp'&&stock[group])links.add(group)
      }
      return {...s,transfers:[...links].sort()}
    })
  }
  return {main:stopsWithLinks(main),branches:branches.map(stopsWithLinks)}
}

const lettering=(family:string)=>(p:Ctx,msg:string,x:number,y:number,size:number,color=ink,max=2048,bold=650)=>{
  p.font=bold+' '+size+'px '+family+',"Apple SD Gothic Neo","Noto Sans KR",sans-serif'
  p.fillStyle=color
  p.fillText(msg,x,y,max)
}
const metroText=lettering('"서울알림체","Seoul Alrim","Seoul"'),railText=lettering('"Korail"')
function line(p:Ctx,color:string,w:number,...points:Point[]){
  p.strokeStyle=color;p.lineWidth=w;p.beginPath()
  points.forEach(([x,y],i)=>i?p.lineTo(x,y):p.moveTo(x,y))
  p.stroke()
}
function dot(p:Ctx,x:number,y:number,r:number,color:string){
  p.fillStyle=color;p.beginPath();p.arc(x,y,r,0,2*Math.PI);p.fill()
}
function badge(p:Ctx,key:string,x:number,y:number,r:number){
  const id=seoulLabel(key).short
  dot(p,x,y,r,colour(key))
  metroText(p,id,x,y+.4,r*1.37,'#fff',r*1.8,800)
}
const span=(i:number,n:number,x0:number,x1:number)=>x0+(x1-x0)*i/Math.max(1,n-1)

// The Line 2 marker board above the doors is asymmetric. The two branches
// turn up the left and right edges. The upper track steps down at Euljiro.
// https://sanjeff.pixnet.net/blog/posts/30581442
function circleStrip(p:Ctx,main:Row,branches:Row[]){
  const type=metroText,tint='#087f47',left=430,right=1760
  const ring=main[0].name===main.at(-1)?.name?main.slice(0,-1):main
  const track=(a:string,b:string)=>{
    const i=ring.findIndex(s=>s.name===a),j=ring.findIndex(s=>s.name===b)
    return i<=j?ring.slice(i,j+1):[...ring.slice(i),...ring.slice(0,j+1)]
  }
  const coords=new Map<StopLabel,Point>()
  const row=(stops:Row,x0:number,x1:number,y:number)=>{
    stops.forEach((s,i)=>coords.set(s,[span(i,stops.length,x0,x1),y]))
  }
  row(track('문래','을지로3가'),left,1264,116)
  row(track('을지로4가','성수'),1334,right,195)
  for(const [name,x,y] of [['건대입구',right,260],['대림',left,260],['신도림',left,195]] as const)
    coords.set(ring.find(s=>s.name===name)!,[x,y])
  row(track('구의','구로디지털단지'),right,left,326)
  const [seongsu,sinjeong]=branches
  row(seongsu.slice(1,2),right,right,135)
  row(seongsu.slice(2),right,1600,78)
  row(sinjeong.slice(1,4),left-84,182,195)
  row(sinjeong.slice(4),182,182,116)
  const route=(stops:Row)=>{
    const positions=stops.map(s=>coords.get(s)!)
    line(p,tint,16,...positions)
    for(const [i,[x,y]] of positions.entries()){
      if(!i)continue
      const [a,b]=positions[i-1]
      p.save()
      p.translate((a+x)/2,(b+y)/2)
      p.rotate(Math.atan2(y-b,x-a))
      for(const d of [-1,1]){
        p.fillStyle='#a2d5ad'
        p.beginPath()
        p.moveTo(d*12,0);p.lineTo(d*4,5);p.lineTo(d*4,-5);p.fill()
      }
      p.restore()
    }
  }
  route([...ring,ring[0]])
  for(const [branch,x] of [[seongsu,right],[sinjeong,left]] as const){
    coords.set(branch[0],[x,195])
    route(branch)
    coords.delete(branch[0])
  }
  for(const [s,[x,y]] of coords){
    const links=s.transfers??[]
    dot(p,x,y,14,links.length?'#152a42':tint)
    dot(p,x,y,11,links.length?'#f4df90':'#f6f7ea')
    type(p,s.code,x,y+1,10,ink,20)
    p.save();p.translate(x+8,y-16);p.rotate(-.74);p.textAlign='left'
    const limit=x===right?85:y===78?60:y===195?106:109
    type(p,s.name,0,0,18,ink,limit,links.length?800:660)
    type(p,s.en,0,15,10,'#3c4650',limit,560)
    p.restore()
    const side=x===right||x===left||x===182
    links.forEach((k,i)=>badge(p,k,side?x-29-21*i:x+(i-(links.length-1)*.5)*21,side?y:y+29,10))
  }
  p.fillStyle='#e6efdb';p.fillRect(1865,15,167,365)
  badge(p,'K2',1915,67,38)
  type(p,'Line 2',1988,81,20,tint,69)
  type(p,'을지로순환선',1949,133,21,tint,147)
  for(const [i,name] of ['일반역','환승역'].entries()){
    const y=169+32*i
    line(p,tint,9,[1882,y],[1920,y])
    dot(p,1901,y,12,i?'#152a42':tint)
    dot(p,1901,y,8,i?'#f4df90':paper)
    type(p,name,1975,y,17,ink,86)
  }
  for(let i=0;i<9;i++)badge(p,'K'+(i+1),1894+i%3*45,247+Math.floor(i/3)*42,16)
  type(p,'Seoul Metro',158,318,32,'#164585',238,860)
  type(p,'서울교통공사',158,350,20,ink,193)
}

function korailKey(p:Ctx,key:string,w:number,tint:string){
  const type=railText,title=seoulLabel(key)
  p.fillStyle='#e2e8e9';p.fillRect(12,21,w,354)
  p.save();p.translate(12+w/2,67);p.transform(1,0,-.19,1,0,0)
  type(p,'KORAIL',0,0,44,'#174796',w-22,880)
  p.restore()
  p.fillStyle=tint;p.fillRect(12,105,w,72)
  type(p,title.name+' 노선도',12+w/2,129,23,paper,w-18,770)
  type(p,title.en,12+w/2,156,15,paper,w-20)
  for(const [i,name] of ['일반역','환승역','역번호'].entries()){
    const y=216+i*42,x=12+w*.228
    if(i===2)type(p,'123',x,y,16,ink,43)
    else {
      line(p,tint,8,[x-21,y],[x+21,y])
      dot(p,x,y,11,tint);dot(p,x,y,7,i?'#f7d54e':paper)
    }
    type(p,name,12+w*.677,y,18,ink,w*.47)
  }
  type(p,'한국철도공사',12+w/2,344,18,'#174796',w-26,810)
}

// The 311834 panel prints Incheon on the left, with two returning
// tracks. Keep the current northern extension and both suburban spurs.
// https://sanjeff.pixnet.net/blog/posts/30109488
// The coloured stops are examples from K1-0.bin, not a claim that all
// variations of the same express service make the same stops.
export const expressSamples=[
  ['K1005','경인 급행','#b32b36','용산 노량진 대방 신길 영등포 신도림 구로 개봉 역곡 부천 송내 부평 동암 주안 제물포 동인천'],
  ['K1603','경원 급행','#b32b36','동두천 동두천중앙 지행 덕정 덕계 양주 의정부 회룡 도봉산 창동 광운대'],
  ['K1901','경부 급행','#b32b36','구로 가산디지털단지 안양 금정 성균관대 수원 병점 오산 서정리 평택 성환 두정 천안 봉명 쌍용 아산 탕정 배방 온양온천 신창'],
  ['K1945','서울 급행','#368049','서울역 금천구청 안양 군포 의왕 성균관대 수원 병점 오산 서정리 평택 성환 두정 천안']
] as const
function lineOneStrip(p:Ctx,main:Row,branches:Row[]){
  const type=railText,blue='#193578',left=238,right=1932,y=94,mid=195,bottom=323
  korailKey(p,'K1',157,blue)
  const row=main.slice().reverse()
  const split=row.findIndex(s=>s.name==='도봉산')+1
  const index=row.findIndex(s=>s.name==='구로')
  const x=(i:number)=>span(i,split,left,right)
  const gx=x(index)
  const [south,...spurs]=branches
  const fold=south.findIndex(s=>s.name==='세마')
  const top=(i:number)=>span(i-1,fold,gx-43,left)
  const points=new Map<string,Point>()
  const place=(s:StopLabel,x:number,y:number):Point=>{
    const pos:Point=[x,y];points.set(s.name,pos)
    return pos
  }
  line(p,blue,13,...row.slice(0,split).map((s,i)=>place(s,x(i),y)),
    [1970,y],[2002,y+34],[2002,bottom-34],[1970,bottom],
    ...row.slice(split).map((s,i)=>place(s,span(i,row.length-split,right,1245),bottom)))
  line(p,blue,13,[gx,y],[gx,mid-21],[gx-21,mid],
    ...south.slice(1,fold+1).map((s,i)=>place(s,top(i+1),mid)),
    [left-27,mid+27],[left-27,bottom-27],[left,bottom],
    ...south.slice(fold+1).map((s,i)=>place(s,span(i,south.length-fold-1,left+17,gx),bottom)))
  for(const [i,[num,label,tint,sequence]] of expressSamples.entries()){
    const ids=sequence.split(' ')
    if(ids.some(id=>!points.has(id)))continue
    const pts=ids.map(s=>points.get(s)!)
    const dx=i===3?25:14
    const path:Point[]=[]
    for(const [j,[a,b]] of pts.entries()){
      const c=b===bottom?b-dx:b+dx
      if(j>0){
        const [,v]=pts[j-1]
        if(b===y&&v===bottom)path.push([1975,bottom-dx],[2002-dx,bottom-28],[2002-dx,y+32],[1975,y+dx])
        if(b===mid&&v===y)path.push([gx+dx,y+dx],[gx+dx,c])
        if(b===bottom&&v===mid)path.push([left,mid+dx],[left,bottom-dx])
      }
      path.push([a,c])
    }
    line(p,tint,3,...path)
    for(const [a,b] of pts){
      const c=b===bottom?b-dx:b+dx
      dot(p,a,c,5.2,tint);dot(p,a,c,2.7,paper)
    }
    const a=1066+206*(i%2),b=212+34*Math.floor(i/2)
    line(p,tint,4,[a,b],[a+32,b])
    type(p,label+'  '+num,a+110,b,16,ink,136)
  }
  type(p,'급행 정차역 예시',1254,181,18,blue,340,800)
  for(const s of [...row,...south.slice(1)]){
    const [a,b]=points.get(s.name)!,links=s.transfers??[]
    const first=b===y,center=b===mid
    dot(p,a,b,10,blue);dot(p,a,b,6,links.length?'#f7d54e':paper)
    const spur=spurs.some(([start])=>start.name===s.name)
    type(p,s.code,a+(spur?15:0),b+(first?-19:center?-18:16),11,ink,spur?22:31)
    p.save();p.translate(a+3,b+(first?-30:center?36:25));p.rotate(first?-1.06:.94)
    p.textAlign='left'
    type(p,s.name,0,0,17,ink,first?66:center?63:46,links.length?800:650)
    p.restore()
    links.forEach((k,i)=>badge(p,k,a+(i-(links.length-1)/2)*15,b+(first?40:center?-37:-35),7.4))
  }
  for(const [start,end] of spurs){
    const [a,b]=points.get(start.name)!
    line(p,blue,5,[a,b-7],[a,b-35],[a+12,b-47],[a+18,b-47])
    dot(p,a+18,b-47,7,blue);dot(p,a+18,b-47,4,paper)
    type(p,end.name,a+47,b-47,14,ink,40)
    type(p,end.code,a+47,b-32,11,ink,40)
  }
}

// A river band on the modern single-line posters sits in the gap between
// adjacent stations. Use station pairs so reversing a service cannot put a
// crossing one station too early.
const riverLegs:Record<string,string[]>={
  K3:['옥수 압구정'],K4:['이촌 동작'],K5:['여의나루 마포','광나루 천호'],
  K8:['장자호수공원 암사역사공원'],Ki:['능곡 김포공항']
}

// https://news.seoul.go.kr/culture/archives/527598
// Seoul's 2025 single-line map guide specifies route colours, station
// numbers and stacked transfer discs. The older 7119 print folds back at
// the right edge to avoid reducing the lettering on a 53-station route.
export function stripMap(p:Ctx,code:string,stops:Row,network?:Network){
  const key=code.slice(0,2),tint=colour(key),ko=isKorail(key)
  const {main,branches}=printedRoutes(code,stops,network)
  const type=ko?railText:metroText,title=seoulLabel(key)
  p.lineJoin='round';p.lineCap='round';p.textAlign='center';p.textBaseline='middle'
  if(!main.length)return
  const inkLine=ko?'#173b78':tint
  p.fillStyle=ko?'#f2f6f8':paper;p.fillRect(0,0,2048,stripHeight)
  if(key==='K2'&&main.length>25&&branches.length===2)return circleStrip(p,main,branches)
  if(key==='K1'&&main.length>60&&branches.length===3)return lineOneStrip(p,main,branches)
  const fold=main.length>25&&(key==='K7'||key==='Kc'||key==='Kd')
  const header=!fold
  if(header){
    p.fillStyle=inkLine;p.fillRect(0,0,2048,8)
    p.textAlign='left'
    type(p,title.name+'  '+title.en,35,37,29,inkLine,437,800)
    p.textAlign='right'
    type(p,ko?'KORAIL':title.operator,2008,37,25,inkLine,267,800)
    p.textAlign='center'
    if(key==='K9'){
      dot(p,1280,38,9,'#d8473a')
      type(p,'급행 정차역   Express stop',1442,38,20,ink,286)
    }
  }
  function mark(stop:StopLabel,x:number,y:number,up:boolean,fs:number,rotation=.94,inline=false){
    const links=stop.transfers??[],side=up?-1:1
    dot(p,x,y,links.length?13:9.5,tint)
    dot(p,x,y,links.length?9.5:6.4,paper)
    if(key==='K9'&&boardable('K9X',stop.name))dot(p,x,y,6,'#d8473a')
    p.save()
    p.translate(x+8,y+side*19)
    p.rotate(rotation*side)
    p.textAlign='left'
    const room=Math.min(190,(up?y-(header?53:9):stripHeight-9-y)-19)/Math.sin(rotation)
    type(p,stop.name,0,0,fs,ink,Math.max(25,room-9),links.length?800:630)
    if(!fold&&fs>=20)type(p,stop.en,0,side*(fs-4),fs===20?9:11,'#465160',Math.max(20,room-20),490)
    p.restore()
    const gajwa=key==='Kc'&&stop.name==='가좌'
    type(p,stop.code,x+(gajwa?17:0),y-side*22,13,ink,gajwa?22:29,660)
    links.forEach((other,i)=>{
      const pitch=fold?15:19
      if(inline)badge(p,other,x+(i-(links.length-1)/2)*pitch,y-side*40,pitch*.48)
      else badge(p,other,x,y-side*(42+20*i),9.7)
    })
  }
  const bend=(a:Point,b:Point)=>line(p,tint,10,a,b)
  // KORAIL's horizontal Gyeongui–Jungang print has a left-hand legend
  // and a return at the right. The Seoul-bound branch leaves at Gajwa.
  // https://www.takeo-traveler.com/2016/01/blog-post_24.html
  if(fold){
    const count=Math.ceil(main.length/2),left=ko?395:134,right=1864,high=ko?116:126,low=394-high
    // Rounded corners match the compressed ceiling-panel silhouette.
    p.strokeStyle=tint;p.lineWidth=11;p.beginPath()
    p.moveTo(left,high);p.lineTo(right,high);p.arc(right,197,197-high,-Math.PI/2,Math.PI/2)
    p.lineTo(left,low)
    p.stroke()
    const position=(i:number):Point=>i<count?[span(i,count,left,right),high]:
      [span(i-count,main.length-count,right,left),low]
    main.forEach((s,i)=>mark(s,...position(i),i<count,20,.85,ko))
    if(ko){
      korailKey(p,key,324,key==='Kc'?'#217967':'#906416')
      for(const [start,...branch] of branches){
        const [x,y]=position(main.findIndex(s=>s.name===start.name))
        line(p,tint,5,[x,y+9],[x,174],[x-25,197],[x-293,197])
        branch.forEach((s,i)=>{
          const a=x-68-i*225
          dot(p,a,197,10,tint);dot(p,a,197,6,paper)
          p.fillStyle='#f2f6f8';p.fillRect(a-104,185,91,24)
          type(p,s.name,a-41,197,16,ink,50)
          type(p,s.code,a-84,197,12,ink,31)
          s.transfers?.forEach((k,j)=>badge(p,k,a+22+20*j,197,9.7))
        })
      }
    }else{
      for(const y of [high,low])badge(p,key,71,y,31)
      type(p,title.name+'   '+title.en,1035,197,24,tint,250,800)
    }
    return
  }
  const loop6=key==='K6'?main.findIndex((s,i)=>i>0&&s.name===main[0].name):-1
  let left=73
  if(loop6>0){
    left=376
    const dots=main.slice(0,loop6).map((_,i):Point=>{
      const a=-i*2*Math.PI/loop6
      return [218+158*Math.cos(a),220+99*Math.sin(a)]
    })
    line(p,tint,10,...dots,dots[0])
    dots.forEach(([x,y],i)=>{
      const stop=main[i]
      dot(p,x,y,11,tint);dot(p,x,y,7,paper)
      const pos=i<4?-1:1
      type(p,stop.name,x,y+pos*25,21,ink,108)
      type(p,stop.code,x,y-pos*21,13,ink,46)
      stop.transfers.forEach((k,j)=>badge(p,k,x+25+j*24,y-pos*21,10))
    })
    type(p,'응암순환',209,215,21,tint,116,800)
    line(p,tint,5,[168,244],[236,244]);line(p,tint,5,[221,234],[236,244],[221,254])
  }
  const row=loop6>0?main.slice(loop6):main,n=row.length
  const last=1915,split=branches.length>0
  const y=split?151:220,fs=n>56?18:n>43?20:22
  const mainX=(i:number)=>span(i,n,left,last)
  for(const pair of riverLegs[key]??[]){
    const i=row.findIndex((s,j)=>s.name+' '+row[j+1]?.name===pair)
    if(i<0)continue
    const x=mainX(i+.5),base=y+83
    p.fillStyle='#cfeaf6';p.fillRect(x-11,65,22,base-65)
    type(p,'한강',x,base+12,14,'#3887ad',42,600)
  }
  bend([left,y],[last,y])
  for(const [i,s] of row.entries()){
    if(i===0&&loop6>0)continue
    mark(s,mainX(i),y,true,fs,n>43?1.06:.99,n<36||split&&key!=='K1'&&n<45)
  }
  if(!split){
    if(loop6<0)badge(p,key,left,322,33)
    type(p,main[0].name+'     ↔     '+main.at(-1)!.name,1080,344,24,inkLine,550)
    for(const [i,n] of ['일반역   Station','환승역   Transfer'].entries()){
      const x=1585+i*214
      line(p,tint,7,[x-21,355],[x+21,355])
      dot(p,x,355,i?13:9.5,tint);dot(p,x,355,i?9.5:6.4,paper)
      type(p,n,x+106,355,16,ink,141)
    }
  }else if(key==='K5'){
    badge(p,key,74,324,34)
    type(p,'방화    ↔    하남검단산  ·  마천',354,324,23,tint,419)
  }
  for(const branch of branches){
    const idx=row.findIndex(s=>s.name===branch[0].name)
    if(idx<0)continue
    const junction=mainX(idx)
    const reverse=key==='K1'||key==='Kf'
    const start=junction+(reverse?-1:1)*(key==='Kf'?94:68)
    const finish=key==='K1'?79:key==='Kf'?112:key==='K5'?last:start+220
    const level=273
    const at=(i:number)=>span(i-1,branch.length-1,start,finish)
    line(p,tint,8,[junction,y+(branch[0].transfers.length?13:9)],
      [start+(reverse?25:-25),level],[at(branch.length-1),level])
    branch.slice(1).forEach((stop,i)=>{
      const x=at(i+1)
      const spur=branches.find(b=>b[0].name===stop.name)
      if(spur){
        line(p,tint,4,[x,level],[x,343],[x+23,369],[x+46,369])
        dot(p,x+46,369,7,tint);dot(p,x+46,369,4,paper)
        type(p,spur[1].name,x+85,369,16,ink,52)
        type(p,spur[1].code,x+85,386,11,ink,52)
      }
      mark(stop,x,level,false,branch.length>18?17:20,1.06,branch.length<14)
    })
  }
}

// This small poster beside the windows is distinct from the strip over a
// door. Use map coordinates and shared transfer nodes. Compress the outskirts
// to keep the central interchanges legible on a 640 × 320 backing.
export function systemMap(p:Ctx,code:string,stops:Row,network?:Network,wide=false){
  if(!network?.K2){
    p.save();p.translate(0,85);p.scale(640/2048,150/stripHeight)
    stripMap(p,code,stops,network)
    p.restore()
    return
  }
  // The KORAIL system strip over the doors has its legend on the left.
  // File:Suin–Bundang Line (Korail Class 319000) 20240713 (01).jpg
  const width=wide?1260:520,type=isKorail(code)?railText:metroText
  if(wide){p.save();p.scale(640/1600,1);p.translate(340,0)}
  const project=(x:number,y:number):Point=>[
    268+70*Math.asinh((x-1500)/3900),149+37*Math.asinh((y-4200)/3700)]
  const anchors:[number,number,number,number][]=[]
  function distort(x:number,y:number):Point{
    const [u,v]=project(x,y)
    let dx=0,dy=0,weight=.001
    for(const [a,b,m,n] of anchors){
      const k=1/(1+(a-u)**2+(b-v)**2)
      dx+=m*k;dy+=n*k;weight+=k
    }
    return [u+dx/weight,v+dy/weight]
  }
  const nodes=new Map<string,{name:string,pos:Point,lines:Set<string>,terminal:boolean}>()
  const metro=Object.values(network).filter(l=>l.code.startsWith('K')&&l.code!=='K9X'&&l.code!=='Kp')
  const positions=wide?stripPositions(metro):undefined
  p.lineJoin='round';p.lineCap='round';p.textAlign='center';p.textBaseline='middle'
  // Anchor the circle line before attaching each interchange. This also
  // prevents the two directional platforms from being printed separately.
  const circle=network.K2.stops
  if(!wide)for(const [i,s] of circle.slice(0,-1).entries()){
    const a=-2.03+i*2*Math.PI/(circle.length-1)
    const pos:Point=[268+87*Math.cos(a),149+53*Math.sin(a)]
    const [u,v]=project(s.x,s.y)
    anchors.push([u,v,pos[0]-u,pos[1]-v])
    nodes.set(interchange('K2',s.name),{name:s.name,pos,lines:new Set(),terminal:false})
  }
  const river:Point[]=[[-16400,-2700],[-10100,600],[-6600,3480],[-1700,5340],[1750,5890],[6170,3990],[7800,4750],[10300,5200],[14750,2610],[17600,1400]]
  if(!wide)line(p,'#cceaf6',6,...river.map(([x,y])=>distort(x,y)))
  const groups=new Set<string>()
  const drawn=new Map<string,Set<string>>()
  for(const route of metro){
    const k=route.code.slice(0,2)
    const ids=route.stops.map((s,i)=>{
      const id=interchange(k,s.name)
      if(!nodes.has(id))nodes.set(id,{name:id==='이수'?id:s.name,pos:positions?.get(id)??distort(s.x,s.y),lines:new Set(),terminal:false})
      const n=nodes.get(id)!
      n.lines.add(k)
      if((!i||i===route.stops.length-1)&&route.code!=='K2')n.terminal=true
      return id
    })
    groups.add(k)
    for(let i=1;i<ids.length;i++){
      // Preserve both colours on shared sections (K4/Kd, Kc/Ki, Kc/Kf).
      const pair=[ids[i-1],ids[i]].sort().join('|')
      if(!drawn.has(pair))drawn.set(pair,new Set())
      const used=drawn.get(pair)!
      if(used.has(k))continue
      const [x,y]=nodes.get(ids[i-1])!.pos,[u,v]=nodes.get(ids[i])!.pos
      const offset=used.size*(wide?2.5:1.6)
      const dx=Math.abs(u-x)<Math.abs(v-y)?offset:0,dy=offset-dx
      line(p,colour(k),k===code.slice(0,2)?2.4:wide?1.8:1.36,[x+dx,y+dy],[u+dx,v+dy])
      used.add(k)
    }
  }
  for(const {pos:[x,y],lines} of nodes.values()){
    const linked=lines.size>1
    dot(p,x,y,linked?(wide?2.9:1.9):(wide?1.72:.92),linked?ink:colour([...lines][0]))
    dot(p,x,y,linked?(wide?2:1.3):(wide?.9:.46),paper)
  }
  const occupied:[number,number,number,number][]=wide?[]:[[0,0,166,36]]
  const priorities='서울역 용산 옥수 자양 강남 잠실 고속터미널 신도림 구로 청량리 김포공항 연신내 왕십리 인천 부평 수원 인천공항2터미널 신창 연천 춘천'.split(' ')
  const labels=new Set([...priorities,...[...nodes].filter(([,n])=>n.terminal||n.lines.size>1).map(([s])=>s),...nodes.keys()])
  for(const id of labels){
    const n=nodes.get(id)
    if(!n)continue
    const {name,pos:[x,y]}=n
    const size=priorities.includes(name)?(wide?8.8:6.8):n.terminal||n.lines.size>1?(wide?7.4:5.65):(wide?5.65:4.35)
    const w=name.length*size+2,h=size+2
    for(const [dx,dy] of [[-w/2,-h-3],[-w/2,3],[3,-h/2],[-w-3,-h/2]]){
      const l=x+dx,t=y+dy
      if(l<5||t<6||t+h>312||l+w>width-2)continue
      if(occupied.some(([a,b,c,d])=>l<a+c&&l+w>a&&t<b+d&&t+h>b))continue
      const cx=l+w/2,cy=t+h/2
      occupied.push([l,t,w,h])
      p.strokeStyle=paper;p.lineWidth=1.8
      type(p,name,cx,cy,size,ink,w)
      p.strokeText(name,cx,cy,w)
      type(p,name,cx,cy,size,ink,w)
      break
    }
  }
  if(wide){
    p.fillStyle='#e6ebef';p.fillRect(-332,6,321,308)
    const dx=code==='Kg'
    type(p,dx?'신분당선':'KORAIL',-256,35,32,dx?colour(code):'#154189',132,850)
    type(p,'광역전철 노선도',-106,35,18,ink,163)
    for(const [i,k] of [...groups].sort().entries()){
      const x=-309+i%2*154,y=69+Math.floor(i/2)*19
      line(p,colour(k),4,[x-10,y],[x+15,y])
      dot(p,x+1,y,8.8,colour(k))
      type(p,seoulLabel(k).short,x+1,y,10,'#fff',14)
      p.textAlign='left';type(p,seoulLabel(k).name,x+26,y,14,ink,110);p.textAlign='center'
    }
    p.restore()
    return
  }
  p.textAlign='left';p.fillStyle=paper;p.fillRect(5,5,160,30)
  type(p,'수도권 전철 노선도',10,15,13,ink,153,800)
  type(p,'Seoul Metropolitan Subway',10,28,7.8,ink,147,560)
  p.fillStyle='#f0f2f4';p.fillRect(527,4,109,312)
  const dy=298/Math.max(1,groups.size)
  for(const [i,k] of [...groups].sort().entries()){
    const y=10+dy*(i+.5)
    line(p,colour(k),2.3,[533,y],[555,y])
    dot(p,544,y,4.5,colour(k))
    p.textAlign='center';type(p,seoulLabel(k).short,544,y,6,'#fff',8)
    p.textAlign='left';type(p,seoulLabel(k).name,562,y,7.6,ink,71)
  }
}
