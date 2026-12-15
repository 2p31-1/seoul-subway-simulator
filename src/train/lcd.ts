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
// Side-by-side door pockets on Line 5 (Woojin) and Line 6 (6000 series).
// The advertising panel stays independent throughout the arrival sequence.
function transferBadge(p:Ctx,id:string,x:number,y:number,r:number){
  const color=stock[id]?.[2]??'#2577a1'
  dot(p,x,y,r,color)
  dot(p,x,y,r*.81,white)
  label(p,seoulLabel(id).short,x,y+1,r*1.33,color,r*1.38)
}

function fiveMap(p:Ctx,stops:readonly StopLabel[],next:string){
  // The schematic is restricted to this service. Gangdong must never point
  // to the Hanam branch on a Macheon train, or vice versa.
  rect(p,0,18,640,342,'#f7f7fa')
  const n=Math.max(1,Math.ceil(stops.length/4))
  const dx=556/Math.max(1,n-1),purple='#9668bd'
  for(let j=0;j<stops.length;j++){
    const row=Math.floor(j/n),k=j%n,s=stops[j]
    const dir=row%2?-1:1,x=320+dir*(k-(n-1)/2)*dx,y=88+row*77
    const active=s.name===next
    if(j+1<stops.length){
      if(k===n-1)rect(p,x-3,y,6,77,purple)
      else rect(p,x,y-3,dx*dir,6,purple)
    }
    dot(p,x,y,active?12:8,purple)
    dot(p,x,y,active?9:6,active?yellow:s.transfers?.length?'#ffce73':white)
    p.save();p.translate(x+4,y-16);p.rotate(-.61)
    label(p,s.name,13,0,active?17:14,active?'#621b98':ink,57)
    p.restore()
  }
}

function lineFive(p:Ctx,stops:readonly StopLabel[],i:number,next:string,destination:string,
  side:number,stopped:boolean,near:boolean,page:number){
  const stop=stops[i],links=stop?.transfers??[],purple='#a27acc'
  const phase=page%4
  const map=!stopped&&!near&&phase===3
  if(map)fiveMap(p,stops,next)
  rect(p,0,0,640,15,purple)
  path(p,purple,513,12,640,12,640,41,536,41)
  label(p,destination+'행',582,23,20,white,93)
  if(map)return
  const first=Math.max(0,Math.min(i-4,stops.length-6))
  const span=stops.slice(first,first+6),dx=542/Math.max(1,span.length-1)
  if(span.length>1)rect(p,49,273,542,8,purple)
  span.forEach((s,k)=>{
    const active=first+k===i,x=span.length===1?320:49+k*dx
    dot(p,x,277,18,white)
    dot(p,x,277,16,active?yellow:purple)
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
    rect(p,0,133,640,43,purple)
    rect(p,68,90,504,134,purple,65)
    rect(p,76,98,488,118,white,59)
    dot(p,136,157,48,'#8756aa')
    label(p,stop?.code||'5',136,159,36,white,84)
    label(p,next,364,139,52,ink,331)
    label(p,stop?.en||'',364,186,25,ink,319,550)
  }
}

function lineSix(p:Ctx,stops:readonly StopLabel[],i:number,next:string,destination:string,
  side:number,stopped:boolean,near:boolean,page:number,now?:number){
  const stop=stops[i],links=stop?.transfers??[],phase=page%8,en=phase%4===1
  const dest=destination==='응암'?'응암순환':destination
  const bg=p.createLinearGradient(0,0,0,169)
  bg.addColorStop(0,'#163560');bg.addColorStop(1,'#15191f')
  p.fillStyle=bg;p.fillRect(0,0,640,360)
  label(p,'서울교통공사',70,26,16,white,118)
  label(p,en?'To '+(stops.find(s=>s.name===destination)?.en||destination):dest+' 행',313,30,39,white,326,550)
  if(now!==undefined){
    const pad=(v:number)=>String(v).padStart(2,'0')
    label(p,pad(Math.floor(now/3600)%24)+':'+pad(Math.floor(now/60)%60),580,29,31,white,104,500)
  }
  // The train advances *up* the orange strip. Select by index rather than
  // station name to keep the two Eungam visits distinct.
  const first=Math.max(0,Math.min(i-1,stops.length-4))
  rect(p,510,65,12,295,'#bb652d')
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

export function passenger(p:Ctx,code:string,stops:readonly StopLabel[],network:Network|undefined,
  next:string,destination:string,side:number,stopped:boolean,near:boolean,page:number,
  i=stops.findIndex(s=>s.name===next),now?:number,ad=Math.floor(page/4)){
  const line=code.slice(0,2),color=network?.[code]?.color||stock[line]?.[2]||'#1356a7'
  if(line==='K5'||line==='K6'){
    rect(p,0,0,1280,360,'#08090e')
    if(line==='K5')lineFive(p,stops,i,next,destination,side,stopped,near,page)
    else lineSix(p,stops,i,next,destination,side,stopped,near,page,now)
    p.save();p.translate(640,0)
    campaign(p,ad,640,line==='K5'?280:360)
    p.restore()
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
  rect(p,0,0,1280,360,ink)
  rect(p,0,0,640,75,color)
  label(p,en?(stopped?'Now':'Next'):near||stopped?'이번 역':'다음 역',121,40,44,white,195)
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
