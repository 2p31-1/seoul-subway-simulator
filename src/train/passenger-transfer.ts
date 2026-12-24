import {type Ctx,dot,ink,metroLabel,path,rect,transferBadge,white} from './passenger-art.ts'
import {seoulLabel,stock} from '../seoul/stock.ts'
import {seatTier,seatDensity} from './seated-load.ts'
import {saloonProfile} from './saloon-profile.ts'
import type {StopLabel} from './printing.ts'
import doors from '../../native/metal/src/port/data/transfer-doors.json' with {type:'json'}

// Seoul Metro, 수도권 도시철도 환승 데이터, 2025-03-17, unrestricted reuse.
// https://data.seoul.go.kr/dataList/OA-22521/F/1/datasetView.do
// Retain numeric alighting positions between different lines only when
// both directions are real neighbouring stations in the network. Group by
// line, interchange station, alighting direction and connecting line. Omit
// conflicting positions for different directions of the same connection.
const rows:Readonly<Record<string,Readonly<Record<string,string>>>>=doors
const cars=(code:string)=>code==='K2S'?4:code==='K2D'?6:stock[code.slice(0,2)][1]
export type Connection={code:string,position:string,car:number,door:number}
export function transferDoors(code:string,stops:readonly StopLabel[],i:number,service:string){
  const stop=stops[i],towards=stops[i+1],line=code.slice(0,2)
  const result:Connection[]=[]
  // Express trains can serve a different platform or run non-stop past
  // the adjacent station used for the data's direction key.
  if(!stop?.transfers?.length||!towards||code==='K9X'||/급행|특급|직통/.test(service))return result
  const row=rows[line+':'+stop.name+':'+towards.name]
  if(!row)return result
  const count=cars(code)
  for(const id of stop.transfers){
    const position=row[id]
    if(!position)continue
    const [car,door]=position.split('-').map(Number)
    if(car<=count)result.push({code:id,position,car,door})
  }
  return result
}

// In place of guessed elevator or stair positions, show a schematic of
// the selected service and known alighting doors. Car numbers always rise
// left to right. This is not a projection of the station floor plan.
export function transferPlatform(p:Ctx,code:string,stop:StopLabel,links:Connection[],car:string,now?:number){
  const line=code.slice(0,2),count=cars(code),color=stock[line][2]
  // Suseo (7HVuXm5Bjfs), Dongjak (JFPudC1PYYY) and Dongdaemun
  // History & Culture Park (AtS9SYdDJV4). Highlight the camera's coach.
  // Use boarding-position numbering throughout, including branch trains.
  const selected=Number(car)
  const showLoad=now!==undefined&&/^K[23457]$/.test(line)
  const density=seatDensity((now??0)/3600,stop.name,stop.transfers?.length)
  const spec={code:line,number:line==='K2'?'2045':''}
  const rowSize=saloonProfile(spec)?.count??6
  const heading=p.createLinearGradient(0,0,640,0)
  heading.addColorStop(0,color);heading.addColorStop(1,'#152238')
  rect(p,0,0,640,360,'#f0f1f2')
  p.fillStyle=heading;p.fillRect(0,0,640,99)
  dot(p,74,49,36,white)
  metroLabel(p,stop.code,74,50,23,ink,61)
  metroLabel(p,stop.name,258,34,37,white,269)
  metroLabel(p,stop.en,258,74,22,white,283,500)
  metroLabel(p,links.length?'빠른 환승':'객실 안내',517,35,28,white,185)
  metroLabel(p,links.length?'Transfer':'Train info',517,71,22,white,185,500)
  if(!links.length&&selected){
    metroLabel(p,'현재 위치',206,154,26,ink,130)
    metroLabel(p,selected+'호차',337,153,34,ink,112)
    metroLabel(p,'Car '+selected,466,154,23,ink,104,500)
  }
  const span=592/count
  for(let i=0;i<count;i++){
    const x=24+span*i
    const current=selected===i+1
    if(current)rect(p,x-1,213,span+2,74,ink,7)
    const tier=showLoad?seatTier(i,density,rowSize,6,spec):0
    const fill=showLoad?['#137bb2','#19846b','#bd552d'][tier]:color
    rect(p,x+1,220,span-2,62,fill,5)
    metroLabel(p,String(i+1),x+span/2,showLoad?252:260,showLoad?19:24,white,span-6)
    if(showLoad){
      if(current)rect(p,x+1,262,span-2,20,ink)
      metroLabel(p,['여유','보통','혼잡'][tier],x+span/2,273,14,white,span-6)
    }
    for(let n=0;n<4;n++){
      const open=links.some(c=>c.car===i+1&&c.door===n+1)
      rect(p,x+3+n*span/4,225,span/4-6,15,open?'#ffdb38':'#dce5ed',2)
      if(open)path(p,'#262c37',x+n*span/4,200,x+(n+1)*span/4,200,x+(n+.5)*span/4,218)
    }
  }
  if(!links.length)return
  const dx=590/links.length
  links.forEach((link,k)=>{
    const x=25+dx*(k+.5),name=seoulLabel(link.code)
    transferBadge(p,link.code,x-41,150,27)
    metroLabel(p,link.position,x+30,151,35,ink,dx-77)
    metroLabel(p,name.name,x,309,22,ink,dx-6)
    metroLabel(p,name.en,x,335,15,ink,dx-6,550)
  })
}
