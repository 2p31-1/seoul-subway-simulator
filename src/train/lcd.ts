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
export function passenger(p:Ctx,code:string,stops:readonly StopLabel[],network:Network|undefined,
  next:string,destination:string,side:number,stopped:boolean,near:boolean,page:number,
  i=stops.findIndex(s=>s.name===next)){
  const line=code.slice(0,2),color=network?.[code]?.color||stock[line]?.[2]||'#1356a7'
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
