import {seoulLabel,stock} from '../seoul/stock.ts'
import {type Ctx,dot,ink,label,localTime,path,rect,transferBadge,white} from './passenger-art.ts'
import {saloonProfile} from './saloon-profile.ts'
import {seatDensity,seatTier} from './seated-load.ts'
import type {Network} from '../lines.ts'
import type {StopLabel} from './printing.ts'

// The 37-inch wide panels use a single feed across the full width.
// 2025 Seoul arrival (oeiz5VCmUB0), Dongtan route (xZdNQbAoyVo),
// car occupancy (3tdAel8qfFg). The gangway has its own amber LED strip.
const purple='#913983',muted='#9294a0',paper='#f8f8fa'

function route(p:Ctx,calls:readonly StopLabel[],network:Network|undefined,i:number){
  // Keep both sections visible when the network is available. Do not
  // colour stations served by a different service as upcoming calls.
  const order=network?.Ko?.stops&&network.KoS?.stops?[...network.Ko.stops,...network.KoS.stops]:
    [...calls].sort((a,b)=>a.code.localeCompare(b.code))
  const gap=1120/Math.max(1,order.length-1)
  const at=(n:number)=>[80+gap*n,168-40*Math.sin(n*Math.PI/3)]
  order.forEach((s,n)=>{
    const [x,y]=at(n),visit=calls.findIndex(c=>c.code===s.code)
    const [u,v]=at(n+1),to=calls.findIndex(c=>c.code===order[n+1]?.code)
    if(n<order.length-1){
      if(to<0&&visit>=0||to>=0&&visit<0){
        for(let k=1;k<9;k++)dot(p,x+k*gap/9,y+(v-y)*k/9,3,'#cdced4')
      }else{
        const active=visit>=0&&Math.max(visit,to)>=i
        path(p,active?purple:muted,x,y-7,u,v-7,u,v+7,x,y+7)
        if(active)for(let k=1;k<4;k++){
          const a=x+k*gap/4,b=y+(v-y)*k/4,d=visit<to?1:-1
          path(p,white,a-4*d,b-4,a+4*d,b,a-4*d,b+4)
        }
      }
    }
  })
  order.forEach((s,n)=>{
    const [x,y]=at(n),visit=calls.findIndex(c=>c.code===s.code)
    const active=visit>=0&&visit===i,color=visit<0?muted:ink
    dot(p,x,y,active?17:12,visit<0||visit<i?muted:purple)
    dot(p,x,y,active?10:7,active?'#ffda72':paper)
    label(p,s.name,x,y+34,active?26:22,color,gap-8)
    label(p,s.en,x,y+58,16,color,gap-10,500)
    const lines=s.transfers??[]
    lines.forEach((id,k)=>transferBadge(p,id,x+(k-(lines.length-1)/2)*24,y-30,12))
  })
}

function arrival(p:Ctx,stop:StopLabel|undefined,next:string,side:number,previous?:StopLabel){
  if(previous){
    rect(p,54,177,373,20,purple)
    dot(p,209,187,20,purple);dot(p,209,187,14,paper)
    label(p,previous.name,209,229,26,ink,276)
    label(p,previous.en,209,256,19,ink,276,500)
    for(let x=87;x<183;x+=33)path(p,white,x,181,x+11,187,x,193)
  }
  rect(p,308,88,645,192,purple,6);rect(p,312,92,637,184,paper,4)
  label(p,'이번 역',396,171,27,ink,130)
  label(p,'This Station',396,201,20,ink,149)
  const links=stop?.transfers??[]
  label(p,next,627,161,63,ink,278)
  label(p,stop?.en||'',627,221,34,ink,275,500)
  if(links.length){
    const step=Math.min(34,130/links.length)
    label(p,'환승',859,112,19,ink,120)
    links.forEach((id,k)=>{
      const y=136+(k+.5)*step
      rect(p,784,y-(step-3)/2,150,step-3,stock[id]?.[2]??purple,10)
      label(p,seoulLabel(id).name,859,y,Math.min(19,step-5),white,135)
    })
  }
  if(!side)return
  const left=side<0,d=left?-1:1
  rect(p,1073,103,83,111,'#555762',6);rect(p,1084,121,33,55,paper,4)
  rect(p,988,210,258,6,'#555762')
  path(p,purple,1115+60*d,135,1115+86*d,135,1115+86*d,119,1115+120*d,147,
    1115+86*d,175,1115+86*d,159,1115+60*d,159)
  label(p,'내리는 문은',1054,244,21,ink,133)
  label(p,left?'왼쪽':'오른쪽',1182,244,27,'#088066',116)
}

function occupancy(p:Ctx,now:number,next:string,transfers:number){
  const spec={code:'Ko',number:'A017'}
  const rowSize=saloonProfile(spec)?.count??7
  const density=seatDensity(now/3600,next,transfers)
  label(p,next.replace(/역$/,'')+'역 안내',1022,105,27,ink,396)
  rect(p,64,148,1152,110,'#cfd7de',52)
  for(let k=0;k<8;k++){
    const tier=seatTier(k,density,rowSize,4,spec),x=192+k*128
    rect(p,x-60,145,120,100,['#217dc7','#75b349','#df6740'][tier],8)
    label(p,['여유','보통','혼잡'][tier],x,183,29,white,108)
    label(p,(k+1)+'호차',x,222,19,white,105)
  }
}

export function gtx(p:Ctx,stops:readonly StopLabel[],network:Network|undefined,i:number,next:string,
  destination:string,side:number,arriving:boolean,page:number,now:number|undefined,speed:number){
  const stop=stops[i],english=page%2===1
  rect(p,0,0,1280,300,paper)
  if(speed>0){
    rect(p,-10,-15,258,66,purple,20)
    label(p,'Speed '+Math.round(speed)+' Km/h',122,25,24,white,215)
  }else label(p,'GTX-A',98,27,30,purple,152)
  label(p,destination+'행',640,26,40,ink,587)
  const dest=stops.find(s=>s.name===destination)?.en||destination
  label(p,'To '+dest,640,61,23,ink,574)
  if(now!==undefined)label(p,localTime(now,true),1162,27,25,ink,200,500)
  if(arriving&&page%4!==2)arrival(p,stop,next,side,stops[i-1])
  else if(page%4===1&&now!==undefined)occupancy(p,now,next,stop?.transfers?.length??0)
  else route(p,stops,network,i)
  rect(p,0,300,1280,60,'#121419')
  const led='#ff9f31'
  label(p,english?(arriving?'This Station':'Next'):arriving?'이번 역':'다음 역',238,331,43,led,288)
  label(p,english?stop?.en||next:next,660,331,50,led,532)
  if(side)label(p,side<0?'◀':'▶',side<0?63:1217,331,43,led,78)
}
