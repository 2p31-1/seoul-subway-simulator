import {readings} from '../scene/signReadings.ts'
import {seoulLabel} from '../seoul/stock.ts'
import {type Ctx,dot,ink,label,path,rect,white} from './passenger-art.ts'
import type {StopLabel} from './printing.ts'

// D13–20 units have a single door display alternating with a printed map.
// Nonhyeon arrival, Lsy6gCMvulI, 00:03 / 00:27 / 00:48. Dongcheon bridge
// video and independent gangway caption: Nx01-gqMsWc.
const red='#cb041b',paper='#fafafa',blue='#008acf',grey='#45434a'
const hanja=(station:string)=>readings[station]?.match(/^[\p{Script=Han}·]+/u)?.[0]??''

// Small connecting-line mark on the map and inside station capsules.
function interchange(p:Ctx,x:number,y:number,r:number){
  dot(p,x,y,r,ink)
  dot(p,x,y,r*.91,white)
  dot(p,x,y,r*.84,'#111d51')
  dot(p,x+r*.23,y-r*.24,r*.54,red)
  dot(p,x+r*.05,y+r*.33,r*.48,'#ffda31')
  dot(p,x-r*.27,y-r*.03,r*.34,'#111d51')
  dot(p,x+r*.26,y+r*.01,r*.24,red)
}

function diagram(p:Ctx,stops:readonly StopLabel[],current:StopLabel,reverse:boolean){
  // Two rows of seven and Pangyo / Jeongja on the return curve.
  const ordered=[...stops].sort((a,b)=>a.code.localeCompare(b.code))
  const active=ordered.findIndex(s=>s.code===current.code)
  const point=(i:number)=>i<7?[68+i*70,98]:i<9?[535,146+63*(i-7)]:[488-70*(i-9),258]
  for(let i=0;i<ordered.length-1;i++){
    const [x,y]=point(i),[a,b]=point(i+1)
    const c=reverse?i<active?red:grey:i>=active?red:grey
    if(y===b)rect(p,Math.min(x,a),y-6,Math.abs(x-a),12,c)
    else if(x===a)rect(p,x-6,y,12,b-y,c)
    else{
      const bottom=i===8,mid=bottom?b-27:y+27
      rect(p,488,bottom?b-6:y-6,20,12,c)
      p.strokeStyle=c;p.lineWidth=12;p.beginPath()
      p.arc(508,mid,27,bottom?0:-Math.PI/2,bottom?Math.PI/2:0)
      p.stroke()
      rect(p,529,bottom?y:mid,12,bottom?mid-y:b-mid,c)
    }
  }
  ordered.forEach((s,k)=>{
    const [x,y]=point(k),relay=s.transfers?.[0]
    const corner=k===7||k===8,tx=corner?587:x,ty=corner?y-6:k<7?71:290
    if(relay)interchange(p,x,y,11)
    else{dot(p,x,y,8,grey);dot(p,x,y,7,white)}
    label(p,s.name,tx,ty,k===active?17:14,ink,67)
    label(p,s.en,tx,ty+15,10,ink,68,500)
    if(relay)label(p,seoulLabel(relay).name,corner?479:x,corner?y:k<7?121:235,12,ink,68,600)
    if(k===active)path(p,'#ffb000',x-6,y-4,x+6,y-4,x,y+5)
  })
  for(const y of [98,258]){
    const sign=reverse===(y===98)?-1:1
    path(p,red,35-18*sign,y-4,35,y-4,35,y-11,35+18*sign,y,35,y+11,35,y+4,35-18*sign,y+4)
  }
  rect(p,466,315,154,31,ink,14)
  label(p,'신분당선    Shinbundang',543,331,15,white,136)
}

function movement(p:Ctx,from:StopLabel,to:StopLabel){
  rect(p,105,139,424,98,'#565154')
  for(let k=0;k<3;k++){
    const x=237+40*k
    path(p,paper,x,168-k*7,x+43,158-k*7,x+43,211-k*4,x,208-k*4)
    rect(p,x+2,174-k*7,33,16+k*3,ink)
    rect(p,x+1,195-k*4,40,7,red)
  }
  rect(p,349,139,53,69,paper,12)
  rect(p,355,147,46,39,ink,7)
  rect(p,352,186,51,7,red)
  for(const x of [362,393])dot(p,x,190,3,white)
  for(const [x,c,s] of [[152,blue,from],[489,red,to]] as const){
    dot(p,x,187,108,c);dot(p,x,187,83,paper)
    label(p,s.name,x,159,34,c,139)
    label(p,s.en,x,194,24,c,145)
    label(p,hanja(s.name),x,222,20,c,130)
  }
}

export function dxLine(p:Ctx,stops:readonly StopLabel[],i:number,next:string,destination:string,
  side:number,page:number,lineStops:readonly StopLabel[]=stops){
  const stop=stops[i]
  rect(p,0,0,640,360,paper)
  rect(p,12,11,127,36,'#10131a',18)
  label(p,destination+'행',75,30,23,white,110)
  rect(p,508,17,19,19,red,2)
  label(p,'DX LINE',581,28,20,ink,77,850)
  if(page%4===0&&stop)diagram(p,lineStops,stop,stops[0].code>stops[stops.length-1].code)
  else if(page%4===1&&stop&&stops[i-1])movement(p,stops[i-1],stop)
  else{
    const transfer=!!stop?.transfers?.length,x=transfer?349:320
    rect(p,123,66,394,151,red,76);rect(p,146,89,348,105,paper,53)
    if(transfer)interchange(p,207,141,35)
    label(p,next,x,126,47,ink,transfer?192:287)
    const second=[stop?.en,hanja(next)].filter(Boolean).join('  |  ')
    label(p,second,x,168,21,ink,transfer?202:265,500)
    if(!side)return
    const gap=page%4===2?0:35
    rect(p,218,227,204,133,'#fff0c6')
    for(const dir of [-1,1]){
      const dx=320+dir*(26+gap)
      rect(p,dx-26,238,52,122,grey);rect(p,dx-24,241,48,116,white)
      rect(p,dx-17,251,34,44,'#cddbe1',5)
    }
    label(p,'내리실문은',230,294,31,ink,147)
    label(p,side<0?'왼쪽':'오른쪽',354,294,32,'#ea8000',95)
    label(p,'입니다',453,294,31,ink,92)
  }
}
