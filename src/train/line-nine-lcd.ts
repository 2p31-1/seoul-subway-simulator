import {seoulLabel} from '../seoul/stock.ts'
import {boardable} from '../seoul/network.ts'
import {readings} from '../scene/signReadings.ts'
import {type Ctx,dot,ink,metroLabel as label,path,rect,transferBadge,white} from './passenger-art.ts'
import {seatDensity,seatTier} from './seated-load.ts'
import {saloonProfile} from './saloon-profile.ts'
import type {Connection} from './passenger-transfer.ts'
import type {StopLabel} from './printing.ts'

const gold='#cb8b37',paper='#fafbfd',dark='#303744'
const localBlue='#155ebc',expressRed='#db4d25'

// On a retrofitted 923 display the ad drops out for a full-width two-row
// route map (YK4iWpAFJ-Y, 01:55–02:01). All stations belong on this page.
// Only the four-station strip below is restricted to the selected working.
export function lineNineMap(p:Ctx,line:readonly StopLabel[],next:string,destination:string,
  express:boolean,now?:number){
  const color=express?expressRed:localBlue
  rect(p,0,0,1280,360,paper)
  rect(p,0,0,1280,59,'#edf1f5')
  rect(p,18,10,119,39,color,20)
  label(p,express?'⑨ 급행':'⑨ 일반',78,31,23,white,103)
  if(now!==undefined){
    const pad=(n:number)=>String(n).padStart(2,'0')
    label(p,pad(Math.floor(now/3600)%12||12)+':'+pad(Math.floor(now/60)%60),211,31,26,ink,121,500)
  }
  const stop=line.find(s=>s.name===next)
  label(p,next,562,31,36,ink,267)
  label(p,stop?.en||'',844,34,22,ink,272,500)
  rect(p,1014,10,242,39,'#252537',21)
  label(p,destination+'행',1135,31,23,white,209)

  const count=Math.ceil(line.length/2),dx=1140/Math.max(1,count-1)
  const y1=132,y2=273,track='#c2b7a3'
  for(const y of [y1,y2])rect(p,70,y-4,1140,8,track)
  p.beginPath();p.strokeStyle=track;p.lineWidth=8
  p.moveTo(1210,y1);p.lineTo(1234,y1);p.quadraticCurveTo(1264,y1,1264,y1+30)
  p.lineTo(1264,y2-30);p.quadraticCurveTo(1264,y2,1234,y2);p.lineTo(1210,y2);p.stroke()
  line.forEach((s,k)=>{
    const top=k<count,odd=k%2!==0,active=s.name===next,rapid=boardable('K9X',s.name)
    const x=70+dx*(top?k:2*count-1-k),y=top?y1:y2
    if(active)dot(p,x,y,24,gold)
    dot(p,x,y,17,rapid?'#c51838':'#9098a3')
    label(p,rapid?'급행':s.code,x,y+1,13,white,29)
    const ty=y+(odd?31:-43),links=s.transfers??[]
    label(p,s.name,x,ty,16,active?expressRed:ink,2*dx-7)
    label(p,s.en,x,ty+16,12,dark,2*dx-7,500)
    links.forEach((link,j)=>transferBadge(p,link,x+15*(j-(links.length-1)/2),y+(odd?62:-61),7))
  })
}

// The 2026 display on set 923 (slH4gvA0DuM, 02:55–07:22) keeps the
// earlier station numbers at the left even when running to Gimpo Airport.
// The four stops are selected from the service, not the geographical line.
function progress(p:Ctx,stops:readonly StopLabel[],visit:number,english:boolean){
  const reverse=Number(stops[0]?.code)>Number(stops.at(-1)?.code)
  const start=Math.max(0,Math.min(visit-(reverse?2:1),stops.length-4))
  const calls=stops.slice(start,start+4),dx=640/Math.max(1,calls.length)
  const at=(i:number)=>dx*((reverse?calls.length-i-1:i)+.5)
  const y=261
  rect(p,0,y-7,640,14,'#e2e5e8')
  calls.forEach((call,k)=>{
    const active=start+k===visit,x=at(k)
    const width=dx-12
    if(active&&k){
      const sign=reverse?-1:1
      for(let n=-1;n<=1;n++){
        const cx=x+sign*(17*n-dx*.5)
        path(p,'#3981c9',cx-9*sign,y-9,cx,y-9,cx+9*sign,y,cx,y+9,cx-9*sign,y+9,cx,y)
      }
    }
    dot(p,x,y,active?31:21,active?gold:'#c9cbce')
    label(p,call.code,x,y+1,active?23:16,active?white:'#6a6b6f',active?56:36)
    label(p,english?call.en:call.name,x,313,20,active?ink:'#545b66',width)
    label(p,english?call.name:call.en,x,339,14,active?dark:'#767c86',width,500)
  })
}

function doorMessage(p:Ctx,side:number){
  const left=side<0
  p.save()
  p.translate(83,160)
  if(left)p.scale(-1,1)
  const blue='#365596'
  rect(p,-34,-49,60,97,blue,8)
  rect(p,-28,-43,48,85,paper,5)
  rect(p,16,-20,14,41,paper)
  dot(p,-2,-28,8,blue)
  path(p,blue,-6,-17,4,-16,16,0,9,4,2,-6,2,7,15,30,7,35,-6,16,-16,33,-24,29,-10,4,-10,-1,-21,10,-26,4)
  path(p,blue,17,-4,40,-4,40,-14,58,0,40,14,40,4,17,4)
  p.restore()
  label(p,'내리실문은 '+(left?'왼쪽':'오른쪽')+' 입니다.',379,142,40,ink,451,600)
  label(p,'Doors are on your '+(left?'left':'right')+'.',379,190,31,ink,446,500)
}

function clock(p:Ctx,now:number){
  const h=Math.floor(now/3600)%24
  const pad=(n:number)=>String(n).padStart(2,'0')
  label(p,h<12?'오전':'오후',56,29,22,ink,80,500)
  label(p,pad(h%12||12)+':'+pad(Math.floor(now/60)%60),56,58,23,ink,92,500)
}

// A game-specific proxy for the occupancy panel. Categories are based on
// the simulated regular seats, not operator data or passengers standing.
const spec={code:'K9',number:'9017'}
const rowSize=saloonProfile(spec)!.count
function carLoad(p:Ctx,now:number,reverse:boolean,selected:number,stop:StopLabel|undefined){
  const density=seatDensity(now/3600,stop?.name,stop?.transfers?.length)
  for(let k=0;k<6;k++){
    const coach=reverse?k:5-k
    const h=seatTier(coach,density,rowSize,6,spec)
    const x=10+91*k
    if(coach+1===selected)rect(p,x-1,104,87,116,ink,11)
    rect(p,x,112,85,103,['#3360b1','#287350','#ba4424'][h],10)
    label(p,(coach+1)+'칸',x+43,139,25,white,75)
    label(p,['여유','보통','혼잡'][h],x+43,186,26,white,75)
  }
  for(const x of [565,594]){
    path(p,'#bac3cd',x,128,x+17,128,x+40,164,x+17,201,x,201,x+23,164)
  }
}

export function lineNine(p:Ctx,stops:readonly StopLabel[],visit:number,next:string,destination:string,
  side:number,arriving:boolean,page:number,express:boolean,now?:number,doors:Connection[]=[],selected=0){
  const stop=stops[visit],links=stop?.transfers??[]
  const phase=page%4,english=page>=4
  const accent=express?expressRed:localBlue
  rect(p,0,0,640,360,paper)
  rect(p,0,0,640,89,'#eff1f3')
  rect(p,0,0,640,7,accent)
  path(p,accent,428,6,640,6,640,53,513,53)
  dot(p,504,24,16,white)
  label(p,'9',504,25,25,accent,24)
  label(p,express?'급 행':'일 반',570,20,27,white,89)
  label(p,express?'EXPRESS':'ALL STOP',570,41,13,white,89)
  if(now!==undefined)clock(p,now)
  dot(p,141,45,36,gold)
  label(p,stop?.code||'9',141,47,27,white,64)
  label(p,next,316,30,32,ink,253,650)
  const secondary=phase%2===1&&readings[next]?readings[next]:stop?.en
  label(p,secondary||'',316,66,19,dark,255,500)
  label(p,destination+'행',539,72,21,dark,177,550)

  if(phase===3&&now!==undefined){
    carLoad(p,now,Number(stops[0]?.code)>Number(stops.at(-1)?.code),selected,stop)
  }else if(phase===1&&side){
    doorMessage(p,side)
  }else if(phase===2&&links.length){
    label(p,'환 승',90,161,42,dark,114,600)
    label(p,'Transfer',237,141,24,dark,143,500)
    label(p,'乗り換え  换乘',237,176,20,dark,149,500)
    const stride=Math.min(90,284/links.length)
    links.forEach((id,n)=>{
      const x=367+n*stride
      const position=doors.find(d=>d.code===id)?.position
      transferBadge(p,id,x,150,Math.min(31,stride*.4))
      label(p,position||seoulLabel(id).name,x,203,position?24:17,dark,stride-3,500)
    })
  }else{
    const to=english?(stops.find(s=>s.name===destination)?.en||destination):destination
    const end=visit===stops.length-1
    const title=english?(arriving?'This stop':'Next stop'):(arriving?'이번 역':'다음 역')
    label(p,phase===3?(english?'For '+to:to+' 방면'):title,320,120,27,dark,566,500)
    const name=english?stop?.en||next:next
    label(p,phase===3?(english?(express?'Express':'Local'):(express?'급행열차':'일반열차')):
      name+(end?(english?' · Last stop':' 종착') :''),320,179,50,ink,566)
  }
  progress(p,stops,visit,english)
}
