// Shared drawing primitives for 16:9 passenger displays. Original campaign art,
// rendered locally so route changes never trigger image downloads.
import {seoulLabel,stock} from '../seoul/stock.ts'
import type {Network} from '../lines.ts'
import type {StopLabel} from './printing.ts'

type Ctx=CanvasRenderingContext2D
const white='#f9fbfa',ink='#101d31',yellow='#ffdc37'
export function rect(p:Ctx,x:number,y:number,w:number,h:number,color:string,r=0){
  p.fillStyle=color
  if(!r)p.fillRect(x,y,w,h)
  else{p.beginPath();p.roundRect(x,y,w,h,r);p.fill()}
}
export function label(p:Ctx,s:string,x:number,y:number,size:number,color=white,max=620,weight=700){
  p.font=weight+' '+size+'px "Korail","Seoul","Apple SD Gothic Neo","Noto Sans KR",sans-serif'
  p.textAlign='center';p.textBaseline='middle';p.fillStyle=color;p.fillText(s,x,y,max)
}
function dot(p:Ctx,x:number,y:number,r:number,color:string){
  p.fillStyle=color;p.beginPath();p.arc(x,y,r,0,2*Math.PI);p.fill()
}
function path(p:Ctx,color:string,...xy:number[]){
  p.fillStyle=color;p.beginPath()
  for(let i=0;i<xy.length;i+=2)p.lineTo(xy[i],xy[i+1])
  p.closePath();p.fill()
}
export function campaign(p:Ctx,variant:number,w=640,h=360){
  p.save();p.scale(w/640,h/360)
  p.beginPath();p.rect(0,0,640,360);p.clip()
  switch(variant%4){
    case 0:{
      const sky=p.createLinearGradient(0,0,0,285)
      sky.addColorStop(0,'#628dda');sky.addColorStop(.55,'#f3a9a0');sky.addColorStop(1,'#ffdda2')
      p.fillStyle=sky;p.fillRect(0,0,640,360)
      dot(p,482,160,83,'#fff4bc')
      path(p,'#97678c',152,247,330,186,412,197,540,123,610,144,640,118,640,256)
      for(let i=0;i<43;i++)rect(p,i*16,235-(i*137%49),15,73,'#5b5883')
      rect(p,523,50,5,105,'#414574');rect(p,517,78,17,21,'#414574');rect(p,516,75,19,5,white)
      rect(p,0,239,640,121,'#4266a1')
      for(let i=0;i<58;i++)rect(p,i*149%640,242+i*59%118,13+i%48,3,i%4?'#919abb':'#ffcb92')
      for(let i=-1;i<6;i++){
        const x=i*132
        rect(p,x,252,14,52,'#242c51')
        for(let j=0;j<8;j++){
          const a=Math.sin(j*Math.PI/8)*42,b=Math.sin((j+1)*Math.PI/8)*42
          path(p,'#432f61',x+j*17,255-a,x+(j+1)*17,255-b,x+(j+1)*17,262-b,x+j*17,262-a)
          rect(p,x+j*17,255-a,3,a,'#432f61')
        }
      }
      rect(p,0,253,640,10,'#222447')
      label(p,'노을 따라 한강 산책',235,112,53,'#322755',420,800)
      label(p,'이촌한강공원  ·  이촌역 4번 출구',223,168,25,'#3c3055',403)
      label(p,'S E O U L    R I V E R S I D E',176,47,18,white)
      break
    }
    case 1:{
      rect(p,0,0,640,360,'#fcedc5')
      for(let i=0;i<3;i++){
        const x=390+i*93
        rect(p,x,50,84,240,['#da4638','#234591','#028372'][i])
        for(let j=0;j<4;j++)dot(p,x+42,83+56*j,28,['#fee084','#ff9980','#9ae2bd'][i])
      }
      rect(p,30,45,100,35,'#dd4b33',17)
      label(p,'기획 전시',80,64,19)
      label(p,'도시의',151,141,72,ink,270,850)
      label(p,'색과 리듬',202,219,76,ink,345,850)
      label(p,'서울의 일상을 담은 그래픽 포스터전',201,287,21,ink,350)
      label(p,'C O L O R   &   R H Y T H M',509,318,16,ink)
      break
    }
    case 2:{
      rect(p,0,0,640,360,'#def3eb')
      dot(p,540,170,205,'#7fd5cc')
      for(let i=0;i<4;i++){
        const x=405+71*i,y=190+i%2*41
        rect(p,x-5,y,10,100,'#375248')
        dot(p,x,y-51,62,i%2?'#299477':'#128267');dot(p,x-16,y-91,34,'#6abb81')
      }
      path(p,'#82bd66',0,308,499,260,640,282,640,360,0,360)
      path(p,'#ffefd3',308,360,561,276,502,324,486,360)
      label(p,'주말엔 전철 여행',152,70,27,'#09776c')
      label(p,'서울숲에서',207,146,68,'#103f38',365,850)
      label(p,'잠시, 쉼',163,218,68,'#103f38')
      label(p,'수인분당선  서울숲역  3번 출구',205,271,24,'#185648',355)
      break
    }
    default:{
      rect(p,0,0,640,360,'#094985')
      rect(p,35,44,139,41,'#c2ebff',24)
      label(p,'지하철 에티켓',104,66,20,'#0a4975')
      label(p,'내리는 분이',207,149,62,white,353)
      label(p,'먼저예요!',187,222,69,yellow,318)
      label(p,'출입문 양쪽에서 기다려 주세요',205,301,25)
      rect(p,413,50,175,259,white,28)
      rect(p,432,71,137,244,'#9cdaf7',9)
      rect(p,491,181,20,113,'#144879')
      path(p,'#144879',454,246,548,246,501,302)
      dot(p,501,126,24,'#144879')
      rect(p,468,157,66,67,'#144879',22)
    }
  }
  p.restore()
}

// Show only the selected service's calls on the moving strip (express trains
// pass the intermediate local stations). Station indices follow travel order.
export function strip(p:Ctx,stops:readonly StopLabel[],i:number,y:number,color:string,en=false){
  const start=Math.max(0,Math.min(i-2,stops.length-5))
  const window=stops.slice(start,start+5)
  rect(p,0,y-8,640,16,color)
  window.forEach((s,k)=>{
    const x=(k+.5)*640/window.length,active=k+start===i
    dot(p,x,y,active?16:11,active?yellow:white);dot(p,x,y,7,ink)
    if(active)path(p,yellow,x-12,y-36,x+12,y-36,x,y-20)
    label(p,en?s.en:s.name,x,y+38,en?20:24,active?yellow:white,121)
  })
}
function transferBadge(p:Ctx,id:string,x:number,y:number,r:number){
  const color=stock[id]?.[2]??'#2577a1'
  dot(p,x,y,r,color)
  dot(p,x,y,r*.81,white)
  label(p,seoulLabel(id).short,x,y+1,r*1.33,color,r*1.38)
}

// The 312000 and Seoul Metro door displays show four calls, with the
// highlighted stop second on Line 1 and third on Line 2 when space allows.
function fourCalls(p:Ctx,stops:readonly StopLabel[],i:number,line:'K1'|'K2'|'K3',en:boolean){
  if(!stops[i])return
  const korail=line==='K1',light=line!=='K2'
  const first=Math.max(0,Math.min(i-(korail?1:2),stops.length-4))
  const span=stops.slice(first,first+4),dx=640/span.length
  const y=korail?288:293,color=korail?'#212577':light?'#ba5617':'#43b43c'
  const bg=light?white:'#08090e',fg=light?ink:white
  rect(p,0,y-11,640,22,color)
  span.forEach((s,k)=>{
    const x=dx*(k+.5),active=first+k===i
    if(active&&k>0){
      for(let j=0;j<3;j++){
        const a=x-dx/2+22*(j-1)
        path(p,yellow,a-8,y-8,a+2,y-8,a+10,y,a+2,y+8,a-8,y+8,a,y)
      }
    }
    dot(p,x,y,20,bg)
    dot(p,x,y,18,active?yellow:white)
    label(p,s.code,x,y+1,15,ink,32)
    label(p,korail||!en?s.name:s.en||s.name,x,korail?322:335,korail?21:24,
      active&&!korail?light?color:yellow:fg,dx-24)
    if(korail)label(p,s.en,x,343,15,fg,dx-24,500)
  })
}

// KORAIL, Yongsan (KwMqnVzstEk, 00:22–00:47). The two panels face the
// passenger in the opposite order to Line 2. Page lengths are approximate.
function lineOne(p:Ctx,stops:readonly StopLabel[],i:number,next:string,destination:string,
  side:number,arriving:boolean,page:number){
  const stop=stops[i],links=stop?.transfers??[],blue='#212577'
  const destEn=stops.find(s=>s.name===destination)?.en
  const en=page%2===1,headline=!arriving&&page%4<2
  rect(p,0,0,640,360,white)
  path(p,'#eceff8',0,0,640,0,640,124,340,48,0,85)
  label(p,'KORAIL',554,33,27,blue,125,850)
  const x=headline?129:49,y=headline?175:42,r=headline?71:24
  dot(p,x,y,r,blue)
  label(p,'1호선',x,y+2,r*.71,white,r*1.66)
  label(p,destination+'행',headline?408:194,headline?148:29,headline?80:30,ink,headline?375:215)
  if(destEn)label(p,'For '+destEn,headline?408:194,headline?213:59,headline?35:19,ink,headline?375:215,500)
  if(headline)return
  label(p,next,320,104,62,ink,575)
  label(p,stop?.en||'',320,154,30,ink,579,550)
  if(side){
    const left=side<0
    label(p,en?'Doors open on the '+(left?'left':'right'):'내리실 문은 '+(left?'왼쪽':'오른쪽')+'입니다',
      320,198,33,'#b62240',530)
    const edge=left?22:618,step=left?21:-21
    path(p,'#b62240',edge,198,edge+step,184,edge+step,212)
  }
  if(links.length){
    const dx=Math.min(300,595/links.length)
    links.forEach((id,k)=>{
      const x=320+dx*(k-(links.length-1)/2),name=seoulLabel(id)
      transferBadge(p,id,x-dx/2+22,243,20)
      label(p,en?name.en:name.name,x+21,243,25,ink,dx-49)
    })
  }
  fourCalls(p,stops,i,'K1',en)
}

// Gangnam (B33AjuvCv4U, 00:04–00:22). The right-hand ad keeps playing
// during door and transfer notices. Facilities vary by platform and car,
// so keep the four calls visible in place of an unverified exit diagram.
// Suseo (Ll-mICu7-QQ, 00:03–00:28) uses a yellow-to-white variant.
function fourStopPanel(p:Ctx,line:'K2'|'K3',stops:readonly StopLabel[],i:number,next:string,dest:string,
  side:number,arriving:boolean,page:number){
  const stop=stops[i],links=stop?.transfers??[],light=line==='K3'
  const color=light?'#b85811':'#329733',fg=light?ink:white
  const phase=page%4,en=phase%2===1
  if(light){
    const bg=p.createLinearGradient(0,0,0,202)
    bg.addColorStop(0,'#edc625');bg.addColorStop(1,white)
    p.fillStyle=bg;p.fillRect(0,0,640,360)
  }else rect(p,0,0,640,360,'#08090e')
  rect(p,0,0,640,7,color)
  path(p,color,412,4,640,4,640,44,455,44)
  label(p,'서울교통공사',83,30,18,fg,135)
  label(p,dest,536,24,26,white,166)
  if(phase===3&&links.length){
    label(p,'환승',320,56,36,fg)
    label(p,'Transfer',320,94,25,fg)
    const h=Math.min(75,144/links.length)
    links.forEach((id,k)=>{
      const y=186+h*(k-(links.length-1)/2),name=seoulLabel(id)
      rect(p,49,y-h*.4,542,h*.8,stock[id]?.[2]??ink,h*.4)
      transferBadge(p,id,320,y,h*.49)
      label(p,name.name,167,y,h*.49,white,188)
      label(p,name.en,472,y,h*.42,white,188)
    })
  }else if(side&&(phase===2||phase===3)){
    const left=side<0
    label(p,'내리실 문은',159,139,49,fg,251)
    label(p,left?'왼쪽':'오른쪽',370,137,56,light?color:yellow,164)
    label(p,'입니다',529,139,49,fg,144)
    label(p,'Doors open on the '+(left?'left':'right'),320,205,34,fg)
  }else{
    label(p,en?(arriving?'This stop':'Next stop'):arriving?'이번역':'다음역',320,63,34,fg)
    dot(p,101,143,57,color)
    label(p,stop?.code||line[1],101,145,37,white,98)
    label(p,en?stop?.en||next:next,390,145,en?58:75,fg,434)
    label(p,en?next:stop?.en||'',320,227,36,fg,572,550)
  }
  fourCalls(p,stops,i,line,en)
}

function routeDiagram(p:Ctx,stops:readonly StopLabel[],i:number,dark=false){
  // The schematic is restricted to this service. Gangdong must never point
  // to the Hanam branch on a Macheon train, or vice versa.
  if(!dark)rect(p,0,18,640,342,'#f7f7fa')
  const n=Math.max(1,Math.ceil(stops.length/4))
  const dx=556/Math.max(1,n-1),color=dark?'#97a649':'#9668bd'
  for(let j=0;j<stops.length;j++){
    const row=Math.floor(j/n),k=j%n,s=stops[j]
    const dir=row%2?-1:1,x=320+dir*(k-(n-1)/2)*dx,y=88+row*77
    const active=j===i
    if(j+1<stops.length){
      if(k===n-1)rect(p,x-3,y,6,77,color)
      else rect(p,x,y-3,dx*dir,6,color)
    }
    dot(p,x,y,active?12:8,color)
    dot(p,x,y,active?9:6,active?yellow:s.transfers?.length?'#ffce73':white)
    p.save();p.translate(x+4,y-16);p.rotate(-.61)
    label(p,s.name,13,0,active?17:14,dark?(active?yellow:white):(active?'#621b98':ink),57)
    p.restore()
  }
}

// Dongjak on set 450 (JFPudC1PYYY, 00:07–00:28) has the same six-call
// strip and capsule as Line 5. Only the latter shows the branch diagram.
function sixStopPanel(p:Ctx,line:'K4'|'K5',stops:readonly StopLabel[],i:number,next:string,destination:string,
  side:number,stopped:boolean,near:boolean,page:number){
  const stop=stops[i],links=stop?.transfers??[],color=line==='K4'?'#77b7e1':'#a27acc'
  const phase=page%4
  const map=line==='K5'&&!stopped&&!near&&phase===3
  if(map)routeDiagram(p,stops,i)
  rect(p,0,0,640,15,color)
  path(p,color,513,12,640,12,640,41,536,41)
  label(p,destination+'행',582,23,20,white,93)
  if(map)return
  const first=Math.max(0,Math.min(i-4,stops.length-6))
  const span=stops.slice(first,first+6),dx=542/Math.max(1,span.length-1)
  if(span.length>1)rect(p,49,273,542,8,color)
  span.forEach((s,k)=>{
    const active=first+k===i,x=span.length===1?320:49+k*dx
    dot(p,x,277,18,white)
    dot(p,x,277,16,active?yellow:color)
    label(p,s.code,x,278,14,active?ink:white,29)
    label(p,s.name,x,312,20,active?yellow:white,95)
    label(p,s.en,x,336,13,active?yellow:white,92,500)
  })
  if(phase===1&&links.length){
    label(p,'환승',320,55,33)
    const h=Math.min(65,155/links.length)
    links.forEach((id,j)=>{
      const y=159+(j-(links.length-1)*.5)*h,c=stock[id]?.[2]??ink
      rect(p,0,y-h*.37,640,h*.74,c)
      transferBadge(p,id,320,y,h*.46)
      label(p,seoulLabel(id).name,179,y,h*.51,white,194)
      label(p,seoulLabel(id).en,467,y,h*.43,white,193)
    })
  }else if((phase===2||phase===1&&!links.length)&&side){
    label(p,'내리실 문은',193,129,42,white,205)
    label(p,side<0?'왼쪽':'오른쪽',370,129,44,yellow,131)
    label(p,'입니다',509,129,42,white,132)
    label(p,'Doors are on your '+(side<0?'left':'right'),320,188,34)
  }else{
    label(p,near||stopped?'이번역':'다음역',320,56,33)
    rect(p,0,133,640,43,color)
    rect(p,68,90,504,134,color,65)
    rect(p,76,98,488,118,white,59)
    dot(p,136,157,48,line==='K4'?'#217ab8':'#8756aa')
    label(p,stop?.code||line[1],136,159,36,white,84)
    label(p,next,364,139,52,ink,331)
    label(p,stop?.en||'',364,186,25,ink,319,550)
  }
}

// Vertical strips on Line 6 and the older Line 8 fleet (wAvtx0caH6Q,
// 00:02–00:17). The revised Line 7 page keeps the station above a route
// diagram or bilingual door message (48NcSGa1jCY, 00:06 and 01:11).
function verticalPanel(p:Ctx,line:'K6'|'K7'|'K8',stops:readonly StopLabel[],i:number,next:string,destination:string,
  side:number,stopped:boolean,near:boolean,page:number,now?:number){
  const stop=stops[i],links=stop?.transfers??[],phase=page%8,en=phase%4===1
  const dest=line==='K6'&&destination==='응암'?'응암순환':destination
  const color=line==='K6'?'#bb652d':stock[line][2]
  const bg=p.createLinearGradient(0,0,0,169)
  bg.addColorStop(0,'#163560');bg.addColorStop(1,'#15191f')
  p.fillStyle=bg;p.fillRect(0,0,640,360)
  label(p,'서울교통공사',70,26,16,white,118)
  label(p,en?'To '+(stops.find(s=>s.name===destination)?.en||destination):dest+' 행',313,30,39,white,326,550)
  if(now!==undefined){
    const pad=(v:number)=>String(v).padStart(2,'0')
    label(p,pad(Math.floor(now/3600)%24)+':'+pad(Math.floor(now/60)%60),580,29,31,white,104,500)
  }
  // The train advances *up* the strip. Select by index rather than
  // station name to keep the two Eungam visits distinct.
  const first=Math.max(0,Math.min(i-1,stops.length-4))
  rect(p,510,65,12,295,color)
  stops.slice(first,first+4).forEach((s,k)=>{
    const active=first+k===i,y=316-76*k
    dot(p,516,y,active?7:4,active?yellow:white)
    const name=en?s.en:s.name
    label(p,name,580,y,22,active?yellow:white,108,500)
    s.transfers?.slice(0,3).forEach((id,n)=>transferBadge(p,id,493-n*25,y,12))
  })
  if(phase%4===2&&links.length){
    label(p,'환 승',98,167,48,white,158,500)
    label(p,'TRANSFER',98,225,29,white,154,500)
    const d=Math.min(136,223/links.length)
    links.forEach((id,k)=>transferBadge(p,id,304+d*(k-(links.length-1)*.5),190,d*.47))
  }else if(line==='K7'){
    dot(p,121,100,35,color)
    label(p,stop?.code||'7',121,102,26,white,62)
    label(p,next,293,83,41,white,247)
    label(p,stop?.en||'',293,124,24,white,247)
    if(side&&(near||stopped||phase%4===1)){
      label(p,'내리실 문은',108,217,33,white,177)
      label(p,side<0?'왼쪽':'오른쪽',254,215,39,'#59c9fb',111)
      label(p,'입니다',362,217,33,white,101)
      label(p,'Doors are on your '+(side<0?'LEFT':'RIGHT'),219,272,29,white,392)
    }else{
      p.save();p.translate(0,138);p.scale(.67,.60)
      routeDiagram(p,stops,i,true)
      p.restore()
    }
  }else if(!near&&!stopped&&phase>=6){
    const lines=['쾌적한 지하철을 위해','휴대전화는 진동으로','설정해 주세요.','동영상이나 음악을','감상하실 때에는','이어폰을 이용해 주세요.']
    for(let k=0;k<4;k++)label(p,lines[k+(phase-6)*2],210,108+60*k,36,white,379,500)
  }else{
    const soft='#cacdd0'
    label(p,en?'STATION':near||stopped?'이 번 역':'다 음 역',86,141,37,soft,147,500)
    label(p,en?stop?.en||next:next,296,141,56,'#fff26b',239,600)
    if(side){
      label(p,en?'DOOR':'내리실문',86,277,37,soft,146,500)
      label(p,en?(side<0?'LEFT':'RIGHT'):(side<0?'왼 쪽':'오 른 쪽'),296,277,54,'#4eb9ff',231,600)
    }
  }
}

// AREX 223, A2075 Seoul to Hongik Univ. The full diagram and five-stop
// views, door messages and the gangway ticker share an atlas. The service
// provides the stop order and transfers. The timing is an approximation.
// https://wmiraew.tistory.com/374
// https://www.youtube.com/watch?v=A2Oj4Jx2TTQ
const airportNames:Record<string,[string,string]>={
  서울역:['ソウル駅','首尔站'],공덕:['孔徳','孔德'],홍대입구:['弘大入口','弘大入口'],
  디지털미디어시티:['デジタル メディア シティ','数码媒体城'],마곡나루:['麻谷ナル','麻谷渡口'],
  김포공항:['金浦空港','金浦机场'],계양:['桂陽','桂阳'],검암:['黔岩','黔岩'],
  청라국제도시:['青羅 国際都市','青罗国际城'],영종:['永宗','永宗'],운서:['雲西','云西'],
  공항화물청사:['空港貨物 ターミナル','机场货运楼'],
  인천공항1터미널:['仁川 国際空港 1ターミナル','仁川机场 1号航站楼'],
  인천공항2터미널:['仁川 国際空港 2ターミナル','仁川机场 2号航站楼']
}
function airportPanel(p:Ctx,stops:readonly StopLabel[],i:number,next:string,dest:string,side:number,
  arriving:boolean,page:number,car:string,opened:number){
  const navy='#103574',accent='#007bbf',pale='#b0bdce',black='#15273e'
  const en=page%2===1,lang=page%4,stop=stops[i]
  const destination=stops.find(s=>s.name===dest)
  rect(p,0,0,1280,360,'#dbe4f4')
  rect(p,16,1,1248,55,navy,10)
  label(p,'A’REX',100,30,35,white,128,850)
  rect(p,175,10,2,38,white)
  label(p,en?'Car No.':'호차번호',220,18,13,white,72)
  label(p,car,220,39,22,white,72)
  rect(p,267,10,2,38,white)
  label(p,en?'To '+(destination?.en||dest):dest+'행',488,30,28,white,398)
  rect(p,735,10,230,36,'#dfebff',18)
  rect(p,978,10,262,36,'#dfebff',18)
  label(p,en?'Railroad Police   1588-7722':'범죄신고   1588-7722',850,29,18,navy,208)
  label(p,en?'Lost & Found   1599-7788':'콜센터 · 유실물   1599-7788',1109,29,18,navy,238)
  rect(p,16,66,1248,222,'#f4f7ff',11)
  const door=side<0?'왼쪽':'오른쪽',english=side<0?'left':'right'
  const arrival=arriving&&page%4<2
  if(arrival){
    label(p,en?'This stop':'이번 역은',231,135,43,black,276)
    label(p,en?stop?.en||next:next,724,135,67,accent,661)
    if(!en)label(p,'입니다',1138,136,43,black,163)
    label(p,en?next:stop?.en||'',640,193,30,black,650,550)
    if(side)label(p,en?'Doors open on the '+english:'내리실 문은 '+door+'입니다',640,249,35,navy)
  }else{
    const span=page%8>=4?5:stops.length
    const first=Math.max(0,Math.min(i-2,stops.length-span))
    const list=stops.slice(first,first+span)
    // The airport is always on the left of the diagram.
    const order=Object.keys(airportNames)
    const reverse=order.indexOf(stops[0]?.name??'')<order.indexOf(stops.at(-1)?.name??'')
    const dx=Math.min(244,1124/Math.max(1,list.length-1))
    const at=(n:number)=>640+(n-(list.length-1)/2)*dx*(reverse?-1:1)
    const left=Math.min(at(0),at(list.length-1)),width=dx*(list.length-1)
    rect(p,left,163,width,14,navy)
    if(i>first){
      const end=at(i-first)
      rect(p,Math.min(at(0),end),163,Math.abs(at(0)-end),14,pale)
    }
    list.forEach((call,k)=>{
      const x=at(k),active=k+first===i,done=k+first<i
      const c=active?accent:done?'#6a7997':black
      const translated=airportNames[call.name]?.[lang-2]
      const name=lang===1?call.en||call.name:translated??call.name
      const rows=lang===0?name.replace(/^(인천공항|공항화물|청라|디지털|김포)/,'$1 ').split(' '):name.split(' ')
      const lines=rows.length>3?[rows.slice(0,2).join(' '),rows.slice(2,-1).join(' '),rows.at(-1)!]:rows
      lines.forEach((line,j)=>label(p,line,x,136-(lines.length-1-j)*23,lang===1?18:21,c,dx-5))
      dot(p,x,170,active?22:17,active?accent:done?pale:navy)
      dot(p,x,170,13,white)
      if(/^(인천공항[12]|김포공항)/.test(call.name))label(p,'✈',x,170,18,navy,22)
      call.transfers?.slice(0,4).forEach((id,j)=>{
        const color=stock[id]?.[2]??navy,w=Math.min(dx-5,138)
        rect(p,x-w/2,195+j*21,w,19,color,9)
        const transfer=seoulLabel(id)
        label(p,lang===1?transfer.en:transfer.name,x,205+j*21,15,white,w-7)
      })
    })
  }
  // Keep the lamp swatches separate from the visible LED on the gangway.
  rect(p,0,300,1280,60,'#0a111a')
  const station=en?stop?.en||next:next
  label(p,station,640,330,47,white,724)
  if(side)label(p,side<0?'◀◀':'▶▶',side<0?158:1122,330,39,'#53ebc9',94)
  for(const s of [-1,1])rect(p,s<0?0:1220,300,60,60,opened===s?'#16ff85':'#626c75')
}

export function passenger(p:Ctx,code:string,stops:readonly StopLabel[],network:Network|undefined,
  next:string,destination:string,side:number,stopped:boolean,near:boolean,page:number,
  i=stops.findIndex(s=>s.name===next),now?:number,ad=Math.floor(page/4),car='',opened=0){
  if(code==='Ke'){
    airportPanel(p,stops,i,next,destination,side,near||stopped,page,car,opened)
    return
  }
  const line=code.slice(0,2),color=network?.[code]?.color||stock[line]?.[2]||'#1356a7'
  if(line==='K4'||line==='K5'||line==='K6'||line==='K7'||line==='K8'){
    rect(p,0,0,1280,360,'#08090e')
    if(line==='K4'||line==='K5')sixStopPanel(p,line,stops,i,next,destination,side,stopped,near,page)
    else verticalPanel(p,line,stops,i,next,destination,side,stopped,near,page,now)
    p.save();p.translate(640,0)
    campaign(p,ad,640,line==='K5'?280:360)
    p.restore()
    return
  }
  if(line==='K1'){
    campaign(p,ad)
    p.save();p.translate(640,0)
    lineOne(p,stops,i,next,destination,side,near||stopped,page)
    p.restore()
    rect(p,632,0,16,360,'#121416')
    return
  }
  const stop=stops[i],en=page%2===1
  // Interchange IDs are resolved by the network builder (e.g. distinguish
  // the two unrelated stations named 신촌).
  const links=stop?.transfers??[]
  const loop=code==='K2'&&stops.length>1&&stops[0].name===stops.at(-1)?.name
  const inner=loop&&[1,-42].includes(+stops[1].code- +stops[0].code)
  const dest=loop?(en?(inner?'Inner Circle':'Outer Circle'):(inner?'내선순환':'외선순환')):
    en?(stops.find(s=>s.name===destination)?.en??destination):destination+'행'
  if(line==='K2'||line==='K3'){
    fourStopPanel(p,line,stops,i,next,dest,side,near||stopped,page)
    p.save();p.translate(640,0)
    campaign(p,ad)
    p.restore()
    rect(p,632,0,16,360,'#121416')
    return
  }
  rect(p,0,0,1280,360,ink)
  rect(p,0,0,640,75,color)
  label(p,en?(near||stopped?'Now':'Next'):near||stopped?'이번 역':'다음 역',121,40,44,white,195)
  label(p,dest,443,40,40,white,337)
  if(stop?.code){
    dot(p,83,175,57,color);dot(p,83,175,50,white)
    label(p,stop.code,83,178,39,ink,95)
  }
  label(p,en?stop?.en||next:next,382,155,en?71:97,yellow,453,800)
  label(p,en?next:stop?.en||'',382,228,36,white,442,550)
  if(side){
    rect(p,0,278,640,82,'#10533e')
    label(p,en?'Doors open on the '+(side<0?'left':'right'):'내리실 문은 '+(side<0?'왼쪽':'오른쪽')+'입니다',320,322,42,white,565)
  }
  p.save();p.translate(640,0)
  if(!stopped&&!near&&page%4<2)campaign(p,Math.floor(page/4))
  else{
    rect(p,0,0,640,75,color)
    label(p,en?'Route information':'정차역 안내',320,40,41)
    strip(p,stops,i,149,color,en)
    if(links.length){
      label(p,en?'Transfer':'갈아타실 곳',105,282,30,white,167)
      const width=404/links.length
      let x=198
      for(const id of links){
        const c=network?.[id]?.color??stock[id]?.[2]??'#2577a1'
        rect(p,x,247,width-7,68,c,31)
        const name=seoulLabel(id)
        label(p,en?name.en:name.name,x+(width-7)/2,283,32,white,width-21)
        x+=width
      }
    }else label(p,en?'Watch your step':'내리실 때 발빠짐 주의',320,287,39,yellow,589)
  }
  p.restore()
  rect(p,632,0,16,360,'#121416')
}
