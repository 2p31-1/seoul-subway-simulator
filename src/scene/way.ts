import {hanLayout,hanSiding,onHan} from './han.ts'
import {ballast} from './ballast.ts'
import * as T from 'three'
import {Batch,PI,random,tint,type ProfilePoint} from './geometry.ts'
import {canvasMap,latin,type Surfaces} from './materials.ts'
import {clamp,smoothstep} from '../lines.ts'
import {Course} from '../course.ts'
import {spans,onTruss} from './bridges.ts'

const offset=(x:number)=>()=>x
const metroDeck=(c:Course,d:number)=>/^K[2347]$/.test(c.line.code)&&spans(c).some(s=>s.a<=d&&d<=s.b)
// Section coordinates are relative to the player's road. At a passing
// loop each extra rail tapers onto the adjoining through road. In a
// four-track corridor both pairs remain separate between the stations.
function splitAt(c:Course,d:number){
  const s=c.nearest(d)
  if(!s.siding)return 0
  const next=c.stations[s.index+(d>s.d?1:-1)]
  if(s.parallel&&next?.parallel&&next.siding)return 1
  return 1-smoothstep(s.half+24,s.half+164,Math.abs(d-s.d))
}
const islandWidth=(c:Course,d:number)=>{
  const s=c.nearest(d)
  return (clamp(s.width||8,7.4,11.4)-.92)*(1-smoothstep(s.half,s.half+85,Math.abs(d-s.d)))
}
export function sidingAt(c:Course,d:number){
  const s=c.nearest(d)
  const base=4.15*splitAt(c,d)
  if(s.siding==='outer')return base+islandWidth(c,d)
  if(s.siding==='inner')return -base-8.08*(1-smoothstep(s.half,s.half+85,Math.abs(d-s.d)))
  if(s.siding==='through')return base
  return -base
}
export function gapAt(c:Course,d:number){
  const han=hanLayout(c,d)
  if(han)return han.gap
  const s=c.nearest(d)
  if(s.siding==='outer'||s.siding==='through')return 3.86+2*sidingAt(c,d)
  if(s.side<0)return 3.86
  return 3.86+islandWidth(c,d)
}
const leftEdge=(c:Course,d:number)=>Math.min(0,sidingAt(c,d))
const rightEdge=(c:Course,d:number)=>gapAt(c,d)-leftEdge(c,d)
export function isTube(c:Course,d:number){
  if(c.line.code.startsWith('K')){
    if(splitAt(c,d))return false
    if(c.track.changeAt!==undefined&&Math.abs(d-c.track.changeAt)<430)return true
    const n=Number(c.before(d).stop.code)
    return n>=405&&n<=408||n>=554&&n<=558||n>=804&&n<=809||n>=924&&n<=938
  }
  return ['E','Z','N','F','Y','I'].includes(c.line.code) || (c.line.code!=='G'&&Math.floor(c.before(d).d/1000)%4===2)
}
export function proportions(c:Course){
  if(c.line.code.startsWith('K'))return {roof:5.86,side:2.94,tubeR:3.06,cy:2.51}
  const small=c.line.code==='E',older=c.line.code==='G'
  return {roof:small?4.45:older?4.78:5.48,side:small?2.38:2.66,tubeR:small?2.44:2.83,cy:small?1.87:2.2}
}
const interval=(a:number,b:number,step:number,fn:(d:number,i:number)=>void,off=0)=>{
  for(let i=Math.ceil((a-off)/step);i*step+off<b-1e-5;i++)fn(i*step+off,i)
}
function plate(kit:Surfaces,key:string,text:string,dark=false){
  if(!kit.has(key))kit.sign(key,canvasMap(256,128,(ctx,w,h)=>{
    ctx.fillStyle=dark?'#121c25':'#e0dfd3';ctx.fillRect(0,0,w,h)
    ctx.fillStyle=dark?'#fcab33':'#20242b';ctx.textAlign='center';ctx.textBaseline='middle'
    ctx.font='800 88px '+latin;ctx.fillText(text,w/2,h*.53,w*.94)
  }),dark?.87:.57)
  return key
}
function rails(b:Batch,a:number,z:number,second:boolean,siding=0){
  const c=b.course,t=c.line.train
  const x0=siding?(d:number)=>siding===1?sidingAt(c,d):gapAt(c,d)-sidingAt(c,d):second?(d:number)=>gapAt(c,d):offset(0)
  if(t.code==='Kp'){
    b.sweep('cement',a,z,[[-1.12,-.67],[-1.12,-.17],[1.12,-.17],[1.12,-.67]],0xa7a8a9,2,2.5,x0)
    for(const s of [-1,1]){
      const x=.88*s
      b.sweep('steel',a,z,[[x-.16,-.17],[x-.16,0],[x+.16,0],[x+.16,-.17]],0x58595b,1,2.5,x0)
    }
    return
  }
  const g=(t.gauge+.067)/2
  const m=c.nearest((a+z)/2)
  const ground=!c.tunnel((a+z)*.5)
  const korean=c.line.code.startsWith('K')
  const deck=onHan(c,(a+z)/2)
  const covered=c.line.code==='K7'&&metroDeck(c,(a+z)/2)
  const bridge=ground&&(deck||c.line.code==='T'&&onTruss(c,(a+z)/2))
  const stone=ground&&c.line.code!=='G'&&!bridge
  const width=1.82
  const pat=(d:number)=>covered?.44:ground?1:.54+.12*Math.cos(d*.83)**2
  if(bridge){
    // The open deck shows dark steel stringers and a narrow grated walk.
    for(const side of [-1,1]){
      const q=g*side
      b.sweep('paint',a,z,[[q-.17,-.57],[q-.17,-.29],[q+.17,-.29],[q+.17,-.57]],0x633e2e,1,2.4,x0)
      const guard=q-side*.216
      b.sweep('grime',a,z,[[guard-.055,-.149],[guard-.053,-.048],[guard+.045,-.048],[guard+.047,-.149]],0x995a35,.71,2.6,x0)
      b.sweep('steel',a,z,[[guard-.045,-.044],[guard+.037,-.044]],0x886045,1,2.6,x0)
    }
    b.sweep('grime',a,z,[[-.23,-.124],[.23,-.124]],0x9d8171,.91,2.3,x0)
    interval(a,z,1.25,d=>b.box('steel',d,x0(d),-.118,.466,.015,.023,0x4d413c))
  }else if(stone&&korean){
    b.sweep(ballast(b.kit),a,z,[[-1.93,-.405,.64],[-1.34,-.237,1.09],[-.99,-.214],[0,-.228],[1,-.214],[1.36,-.232,1.09],[1.93,-.405,.62]],0xe3d8cc,1.84,2.5,x0,pat,true)
  }else b.sweep(stone?'stone':'bed',a,z,[[-width,-.32,.2],[-1.34,-.274,.64],[-1,-.264],[-.5,-.29],[0,-.28],[1.1,-.275],[1.5,-.28,.55],[width,-.32,.2]],stone?0xada9a5:0x9d9b99,stone?1.35:2.4,2.5,x0,pat)
  if(!bridge)b.sweep('rubber',a,z,[[-1.77,-.42],[1.77,-.42]],0x252226,1,3,x0)
  for(const s of [-1,1]){
    const x=g*s
    b.sweep('grime',a,z,[[x-.07,-.15,.4],[x-.068,-.132],[x-.012,-.112],[x-.011,-.052],[x-.035,-.044],[x-.033,-.013],[x+.032,-.013],[x+.035,-.044],[x+.011,-.052],[x+.012,-.112],[x+.071,-.132],[x+.07,-.15,.4]],0xa88570,.65,2.2,x0,undefined,korean)
    b.sweep('chrome',a,z,[[x-.034,-.02,.55],[x-.032,-.004],[x-.02,0],[x+.022,0],[x+.033,-.004],[x+.034,-.02,.52]],0xeceef2,1,2,x0,undefined,korean)
    b.sweep('rubber',a,z,[[x-.135,-.194,.25],[x,-.195,.06],[x+.135,-.194,.25]],0x392c22,1,2,x0,undefined,korean)
  }
  if(c.line.code==='E'){
    b.sweep('steel',a,z,[[-.18,-.095],[-.145,-.074],[.145,-.074],[.18,-.095]],0xa9a8a1,1,2,x0)
  }
  const rng=random(Math.round(a*112))
  interval(a,z,.625,d=>{
    const x=x0(d),roll=b.frame(d).roll*c.layoutSign(d)
    const concrete=korean&&ground&&!bridge
    b.box('sleeper',d,x,-.212,concrete?2.47:2.26,.124,concrete?.248:.216,tint(bridge?0x553d32:concrete?0xb0a79a:ground?0x716862:0x544f4a,.61+rng()*.42),0,0,roll)
    if(second)return
    for(const side of [-1,1]){
      const h=side*g*Math.sin(roll)
      b.box('steel',d,x+side*g,h-.144,.266,.018,.151,0x50382b,0,0,roll)
      for(const clip of [-1,1]){
        b.box('base',d,x+side*g+clip*.092,h-.119,.05,.044,.075,0x594336,0,.14,roll)
        if(concrete)b.box('steel',d,x+side*g+clip*.078,h-.092,.068,.024,.089,0x695141,0,0,roll+clip*.27)
      }
    }
  })
  if(t.wire){
    const h=t.wire
    b.sweep('steel',a,z,[[-.019,h-.013,.64],[-.012,h+.02],[.012,h+.02],[.019,h-.013,.64]],0x958679,1,2,x0)
    if(ground&&korean&&!covered){
      const messenger=(d:number)=>{
        const u=((d-2)%30+30)%30/30
        return b.coord(d,x0(d),h+1.1-2.55*u*(1-u))
      }
      const n=Math.ceil((z-a)/3)
      for(let j=0;j<n;j++)b.rod('steel',messenger(a+(z-a)*j/n),messenger(a+(z-a)*(j+1)/n),.017,0x3c3730)
      interval(a,z,5,d=>b.rod('steel',b.coord(d,x0(d),h),messenger(d),.013,0x585551),2)
      return
    }
    b.sweep('steel',a,z,[[-.035,h+.045],[-.035,h+.13],[.035,h+.13],[.035,h+.045]],0x75756e,1,2,x0)
    interval(a,z,7.5,d=>{
      const x=x0(d),top=covered?6.82:proportions(c).roof
      b.box('steel',d,x,h+.141,.23,.055,.126,0xa8acac)
      if(covered||c.tunnel(d)||Math.abs(d-m.d)<=m.half){
        b.box('steel',d,x,(top+h)/2,.053,top-h-.2,.05,0x515357)
        b.pole('base',d,x,h+.26,.077,.16,0x968c6e)
        b.box('steel',d,x,top-.17,1.75,.087,.08,0x7b7d7c)
      }
    },.23)
  }else{
    const side=m.side>0?-1:1
    const x=1.15*side
    b.sweep('rubber',a,z,[[x-.085,.064],[x-.087,.177],[x+.085,.177],[x+.085,.064]],0x77654e,1,2,x0)
    b.sweep('steel',a,z,[[x-.055,.085],[x-.055,.117],[x+.055,.117],[x+.055,.085]],0x847661,1,2,x0)
    interval(a,z,2.5,d=>{
      b.box('base',d,x0(d)+x,.006,.115,.29,.09,0x4c3c36)
      b.box('base',d,x0(d)+x,.195,.18,.02,.063,0x423c34)
    })
  }
}
function tunnel(b:Batch,a:number,z:number,tube:boolean){
  const c=b.course,dim=proportions(c),r=dim.tubeR,cy=dim.cy
  const h=dim.roof,wall=tube?r:dim.side
  const other=(d:number)=>rightEdge(c,d),left=(d:number)=>leftEdge(c,d)
  const pow=(d:number,_x:number,y:number)=>{
    return (.26+.74*Math.pow(.5+.5*Math.cos((d-1.25)*PI/7.5),3))*(.48+.4*Math.min(1,y/1.2))*(.89+.11*Math.sin(d*.24))
  }
  // Close the structure under both tracks, including the centre service path
  // where tracks diverge to wrap around island platforms.
  b.sweep('bed',a,z,[[-wall-(tube?.4:13),-.39],[tube?wall+.2:wall+30,-.39]],0x474444,2.6)
  if(tube){
    const profile:ProfilePoint[]=[]
    for(let i=0;i<=28;i++){
      const t=-.34*PI+i/28*PI*1.68
      profile.push([r*Math.cos(t),cy+r*Math.sin(t)])
    }
    b.sweep('liner',a,z,profile,0xadafb5,2.4,1.6,undefined,pow)
    interval(a,z,1.25,(d,j)=>{
      let prev=b.coord(d,r*Math.cos(-.33*PI),cy+r*Math.sin(-.33*PI))
      for(let i=1;i<=16;i++){
        const theta=(-.33+i/16*1.66)*PI
        const next=b.coord(d,r*Math.cos(theta),cy+r*Math.sin(theta))
        b.rod('rubber',prev,next,j%6===0?.04:.017,0x302d2a)
        if(i%2===0&&j%3===0)b.box('steel',d,(r-.04)*Math.cos(theta),cy+(r-.04)*Math.sin(theta),.095,.08,.16,0x625b52)
        prev=next
      }
    })
  }else{
    b.sweep('cement',a,z,[[-wall,-.3,.36],[-wall,.1],[-wall,h-.59],[-wall+.32,h-.25]],0x948884,2.55,1.5,left,pow)
    b.sweep('cement',a,z,[[wall-.32,h-.25],[wall,h-.59],[wall,.1],[wall,-.3,.36]],0x928a85,2.55,1.5,other,pow)
    b.sweep('liner',a,z,[[-wall+.25,h-.22,.57],[1.94,h],[wall+32,h+.55,.56]],0x868178,2.55,2.25,left,pow)
    b.sweep('liner',a,z,[[-2.3,h-.015,.57],[wall-.24,h-.21,.57]],0x766e62,2.55,2.25,other,pow)
    b.sweep('bed',a,z,[[.75,-.355],[wall+1,-.355]],0x575450,3.4)
    const korean=c.line.code.startsWith('K')
    interval(a,z,korean?6:4.4,(d,i)=>{
      const x=other(d)/2
      if(x>1.83&&!splitAt(c,d)){
        b.box('column',d,x,h/2-.27,korean?.4:.28,h+.22,korean?.52:.26,korean?0x918e82:0x494746)
        if(korean){
          b.box('cement',d,x,h-.56,.63,.94,.77,0x888982)
          for(let j=0;j<4;j++)b.box('paint',d,x,.46+j*.16,.404,.144,.524,j%2?0x262719:0xe1b23c)
        }
        b.box('base',d,x,h-.39,.56,.26,.42,0x5a5149)
        if(i%4===1)b.box('paint',d,x,.81,.306,.116,.274,0xbaa266)
        b.box('base',d,x,h-.24,other(d)+wall*2,.23,.24,0x443e38)
      }
    })
  }
  const intervalX=(s:number,d:number)=>s*(wall-(tube?.36:.04))+(s===1&&!tube?other(d):left(d))
  for(const side of [-1,1]){
    const shift=(d:number)=>intervalX(side,d)
    const w=.41*side
    b.sweep('cement',a,z,[[-w,-.29,.45],[-w,.06],[w*.95,.06,.2]],0x77736d,1.8,2.6,shift,pow)
    for(let i=0;i<8;i++){
      const y=.43+i*.124+(i>4?.44:0)
      const x=-side*(.15+(i%2)*.035)
      const rr=i===5?.062:.041
      b.sweep(i>4?'steel':'rubber',a,z,[[x-rr,y],[x-rr*.65,y+rr],[x+rr*.63,y+rr],[x+rr,y],[x+rr*.55,y-rr],[x-rr*.64,y-rr],[x-rr,y]],i===7?0x633326:i>4?0x595354:0x26272c,1,3.25,shift)
    }
    interval(a,z,2.5,(d,i)=>{
      const x=shift(d)
      b.box('steel',d,x-side*.055,1.14,.085,1.72,.058,0x5c564c)
      for(const y of [.35,1.41,1.96])b.box('steel',d,x-side*.13,y,.34,.05,.061,0x6d635a)
      if(i%8===4){
        b.box('paint',d,x-side*.201,1.05,.22,.55,.46,0x7a2921)
        b.box('dim',d,x-side*.32,1.22,.03,.06,.31,0xd3c7ad)
      }
    })
  }
  interval(a,z,7.5,(d,i)=>{
    const s=i%2===0?-1:1
    const y=tube?cy+.67:2.85
    const x=intervalX(s,d)-s*.135
    b.box('steel',d,x,y,.143,.21,1.64,0x54544f)
    b.box('lamp',d,x-s*.09,y,.058,.084,1.45,i%9===0?0xffc85c:0xc4e4fe)
    b.box('base',d,x-s*.09,y,.07,.12,.022,0x6d7275)
    if(i%2===0)b.box('dim',d,-1.73,.09,.085,.1,.14,0xffdab1)
  },1.25)
  interval(a,z,50,(d)=>{
    const x=intervalX(-1,d)+.34
    const km=Math.floor(c.chainage(d)/100)
    const key=plate(b.kit,'km'+km,(km/10).toFixed(1))
    b.ownSign(key)
    b.box('paint',d,x,1.83,.38,.22,.045,0x433f39)
    b.face(key,d-.026,x,1.83,.35,.185,0)
  })
  if(c.line.code.startsWith('K')){
    // Seoul-style wall-mounted service walkway, power cabinets and repeater lamps.
    const x=-wall+(tube?.74:.48)
    b.sweep('cement',a,z,[[x-.46,.26],[x+.34,.26],[x+.34,-.23]],0x73726c,1,3,left)
    b.sweep('paint',a,z,[[x+.22,.265],[x+.33,.265]],0xe8be32,1,3,left)
    interval(a,z,24,d=>{
      if(left(d))return
      b.box('steel',d,x,1.17,.31,1.46,.82,0x8e948d)
      b.box('paint',d,x+.162,1.54,.035,.16,.45,0xd4a72a)
      b.box('lamp',d,x+.21,2.76,.06,.19,.53,0xc1ffd1)
    })
    interval(a,z,220,d=>seoulSignal(b,d,tube||splitAt(c,d)?left(d)-2.01:gapAt(c,d)/2),36)
    return
  }
  interval(a,z,137.5,d=>{
    const x=1.8
    b.box('rubber',d,x,1.56,.21,.63,.125,0x151719)
    b.box('steel',d,x,.68,.055,1.6,.051,0x635e5d)
    b.box('light',d-.077,x,1.72,.086,.086,.036,new T.Color(.025,2.52,1.16))
    b.box('base',d-.077,x,1.49,.084,.084,.036,0x422d28)
  },42)
}
function seoulSignal(b:Batch,d:number,x:number){
  b.pole('steel',d,x,.83,.057,2.12,0xb2b8ba)
  b.box('rubber',d,x,2.06,.37,1.03,.21,0x1a1e1c)
  for(let i=0;i<3;i++){
    const y=2.37-i*.31
    b.rod('rubber',b.coord(d-.09,x,y),b.coord(d-.19,x,y),.136,0x131513)
    b.rod(i===0?'light':'base',b.coord(d-.188,x,y),b.coord(d-.21,x,y),.098,i===0?0x38ff98:0x40211f)
    b.box('rubber',d-.25,x,y+.14,.3,.028,.29,0x14191c)
  }
  b.box('paint',d,x,1.24,.34,.26,.042,0x333c40)
  const id=plate(b.kit,'kr-'+Math.round(d),String(Math.floor(Math.abs(d)/100)),true)
  b.ownSign(id);b.face(id,d-.03,x,1.24,.32,.21,0)
}
function viaduct(b:Batch,a:number,z:number){
  const c=b.course
  if(onHan(c,(a+z)/2))return
  if(metroDeck(c,(a+z)/2))return metroViaduct(b,a,z)
  if(c.line.code.startsWith('K'))interval(a,z,520,d=>seoulSignal(b,d,-2.12),55)
  if(c.line.code==='T'&&onTruss(c,(a+z)/2)){
    const width=gapAt(c,(a+z)/2)
    for(const [x,s] of [[-2.42,-1],[width+2.42,1]]){
      b.sweep('steel',a,z,[[x-.52,-.24],[x-.52,-.14],[x+.52,-.14],[x+.52,-.24]],0x8c8984,1)
      b.sweep('paint',a,z,[[x-.43,-.84],[x-.43,-.44],[x+.43,-.44],[x+.43,-.84]],0x828c90,1)
      for(const y of [.32,.7,.99]){
        b.sweep('steel',a,z,[[x+s*.12,y-.014],[x+s*.12,y+.014],[x+s*.164,y+.014],[x+s*.164,y-.014]],0x83888a,.72)
      }
      interval(a,z,2.5,d=>b.box('steel',d,x+s*.131,.431,.051,1.167,.06,0x979fa2))
      interval(a,z,.89,d=>b.box('rubber',d,x,-.13,1.04,.018,.015,0x474342))
    }
    b.sweep('grime',a,z,[[1.47,-.22],[1.47,-.12],[width-1.47,-.12],[width-1.47,-.22]],0x938777,1.18)
    interval(a,z,2.575,d=>b.box('paint',d,width*.5,-.613,width+5.84,.569,.244,0x778489))
    return
  }
  // From an open portal the rails climb through a concrete cutting before
  // reaching viaduct level. Follow the modelled ground instead of the camera.
  const mid=(a+z)/2
  const openBank=/^K[1c-fhi]/.test(c.line.code)&&!c.track.water?.some(([q,r])=>mid>q-30&&mid<r+30)
  const yard=c.nearest(mid)
  if(hanLayout(c,mid))return
  if(openBank&&yard.stop.name==='용산'&&Math.abs(mid-yard.d)<490){
    const width=34+Math.max(0,27-Math.abs(mid-yard.d)/10)
    b.sweep('stone',a,z,[[-width,-.72,.33],[-width*.7,-.61,.54],[-4,-.59,.68],[4,-.56,.74],[width*.7,-.61,.51],[width,-.7,.37]],0x85745a,1.75)
    const rng=random(Math.round(mid*52))
    for(const sign of [-1,1]){
      const edge=sign<0?leftEdge:rightEdge
      const shift=(d:number)=>edge(c,d)+sign*3.24
      b.sweep('cement',a,z,[[-.23,-.44],[-.23,-.234],[-.18,-.234],[-.18,-.41],[.18,-.41],[.18,-.234],[.23,-.234],[.23,-.44]],0x898575,.8,2,shift)
      interval(a,z,1.3,d=>{
        if(rng()>.64)return
        for(let i=0;i<5;i++){
          const h=.07+rng()*.25
          b.box('base',d+rng()*.66,shift(d)+sign*(.36+rng()*.57),h*.5-.54,.051,h,.11,rng()<.6?0x647035:0x796942,0,rng()-.5,rng()-.5)
        }
      })
    }
  }
  const banks=Math.max(1,Math.ceil((z-a)/4))
  for(let n=0;n<banks;n++){
    const start=a+n*(z-a)/banks,end=a+(n+1)*(z-a)/banks
    const d=(start+end)*.5,span=end-start+.09,p=c.frame(d)
    const upper=c.surfaceLevel(d)-p.y
    const river=c.track.water?.some(([q,r])=>d>q-10&&d<r+10)
    for(const s of [-1,1]){
      const x=s<0?leftEdge(c,d)-2.83:rightEdge(c,d)+2.83
      if(upper>-.8){
        b.box('cement',d,x,(upper-.8)*.5,.38,upper+1.6,span,0x958d82)
        b.box('column',d,x,upper+.45,.46,.78,span,0x777675)
        b.box('steel',d,x,upper+.89,.44,.09,span,0x52565a)
        b.box('column',d,x-s*.22,(upper+.78)*.5,.084,upper+.91,.087,0x514e48)
      }
      if(!river&&!c.line.code.startsWith('K')){
        b.box('base',d,x+s*12.54,upper-.32,25,.53,span+1.31,0x696c67)
        b.box('base',d,x+s*2.4,upper-.08,4,.12,span+.25,0x777976)
      }
    }
  }
  b.sweep('cement',a,z,[[-2.72,-1.33],[-2.72,-.35],[-2.6,-.35],[2.52,-.35],[2.52,-1.33]],0xacaaa2,2)
  b.sweep('cement',a,z,[[-2.52,-1.33],[-2.52,-.35],[2.72,-.35],[2.72,-1.33]],0xacaaa2,2,3.2,d=>rightEdge(c,d))
  for(const side of [-1,1]){
    const edge=side*2.48
    const x0=side===-1?(d:number)=>leftEdge(c,d):(d:number)=>rightEdge(c,d)
    if(openBank){
      const profile:ProfilePoint[]=[[1.72,-.31,.55],[2.53,-.44],[3.06,-.48],[4.8,-1.64,.56],[9.1,-8.2,.47],[13,-17,.4]]
      b.sweep('stone',a,z,side===1?profile:profile.map(([x,y,k])=>[-x,y,k] as ProfilePoint).reverse(),0x988b75,2.15,2.5,x0)
      const q=side*2.69
      b.sweep('cement',a,z,[[q-.22,-.42],[q-.22,-.19],[q+.22,-.19],[q+.22,-.42]],0xb5afa1,1,2,x0)
      interval(a,z,1.54,d=>b.box('base',d,x0(d)+q,-.18,.44,.025,.021,0x413e36))
      interval(a,z,3.2,d=>b.box('steel',d,x0(d)+side*4,-.52,.07,2.11,.07,0x767971))
      for(const y of [-.44,.03,.48]){
        const x=side*4
        b.sweep('steel',a,z,[[x,y-.019],[x,y+.019],[x+.032,y+.019]],0x888782,1,2,x0)
      }
      continue
    }
    b.sweep('cement',a,z,[[edge,-.4,.7],[edge,.83],[edge+side*.23,.83],[edge+side*.23,-.4]],0xdadbd7,2,2.5,x0)
    for(const y of [1.02,1.23])b.sweep('steel',a,z,[[edge,y-.03],[edge,y+.03],[edge+.04,y+.03]],0xbec6c6,1,2,x0)
    interval(a,z,2.4,d=>b.box('steel',d,x0(d)+edge,1.02,.05,.5,.05,0x6b7073))
  }
  interval(a,z,30,d=>{
    if(c.line.code==='T'&&c.track.water?.some(([u,v])=>v-u>400&&Math.abs((u+v)*.5-d)<529))return
    const h=6.5
    for(const x of [leftEdge(c,d)-2.29,rightEdge(c,d)+2.29]){
      b.box('steel',d,x,h*.5,.18,h,.18,0x737778)
      b.box('base',d,x,.45,.33,.92,.33,0x999a91)
      if(c.line.code.startsWith('K')){
        for(const k of [-1,1])b.box('steel',d+.12*k,x,h*.5,.29,h,.047,0x949395)
        const inner=x+(x<0?1:-1)*1.51
        b.rod('steel',b.coord(d,x,h-1.73),b.coord(d,inner,h-.3),.068,0x5f6869,.105)
        b.box('steel',d,x,.96,.42,.087,.4,0x53524d)
      }
    }
    b.box('steel',d,gapAt(c,d)/2,h-.18,rightEdge(c,d)-leftEdge(c,d)+4.86,.31,.21,0x777f83)
    for(const x of [0,rightEdge(c,d)]){
      b.box('rubber',d,x,5.42,.039,1.66,.039,0x474b47)
      b.pole('paint',d,x,5.9,.09,.42,0xada99f)
      if(c.line.code.startsWith('K')){
        for(let n=0;n<6;n++)b.pole('paint',d,x,5.68+n*.078,.149,.041,0x726451)
        const anchor=x===0?leftEdge(c,d)-2.29:rightEdge(c,d)+2.29
        b.rod('steel',b.coord(d,x,4.72),b.coord(d,anchor,5.17),.043,0x777a76)
      }
    }
  },2)
}
function portal(b:Batch,d:number,narrow:boolean){
  const c=b.course,{roof,side,tubeR,cy}=proportions(c)
  const other=gapAt(c,d)
  const h=narrow?tubeR+cy-.16:roof-.19
  const wall=narrow?tubeR-.1:side
  for(const x of [-wall-.45,wall+other+.45]){
    b.box('cement',d,x,h/2,.96,h+1,.55,0x88827d)
    b.box('rubber',d,x,h*.5,1.04,h-1.3,.57,0x333847)
  }
  if(narrow)b.box('liner',d,other,h/2,Math.max(.1,other),h+1,.45,0x7a736e)
  b.box('cement',d,other/2,h+.85,other+2*wall+4.5,1.78,.7,0x7a7c78)
  b.box('steel',d,other/2,h-.11,other+2*wall,.15,.18,0x403732)
  for(const side of [-1,1]){
    const x=side<0?-1.82:1.81
    b.box('dim',d-.4,x,.54,.13,.22,.04,0xffbd42)
  }
}
export function trackSection(c:Course,kit:Surfaces,a:number,z:number){
  const b=new Batch(c,kit,'Track '+Math.round(a))
  const split:number[]=[a,z]
  const han=c.track.han
  if(han)for(const d of [han.north,han.south,han.yongsan-c.dir*650,han.noryangjin+c.dir*460])if(d>a&&d<z)split.push(d)
  const transitions:number[]=[]
  if(c.line.code==='T'||/^K[2347]$/.test(c.line.code))for(const span of spans(c))if(span.truss||c.line.code!=='T')for(const d of [span.a,span.b])if(d>a&&d<z)split.push(d)
  for(const st of c.stations){
    if(st.siding)for(const d of [st.d-st.half-164,st.d+st.half+164])if(d>a&&d<z)split.push(d)
    if(st.d-st.half>=z||st.d+st.half<=a)continue
    for(const d of [st.d-st.half,st.d+st.half])if(d>a&&d<z)split.push(d)
  }
  for(let i=1;i<c.track.zones.length;i++){
    const d=c.track.zones[i][0]
    if(d>a&&d<z&&c.track.zones[i-1][1]!==c.track.zones[i][1]){
      split.push(d);transitions.push(d)
    }
  }
  split.sort((x,y)=>x-y)
  for(let j=0;j<split.length-1;j++){
    const start=split[j],end=split[j+1],mid=(start+end)/2
    if(end-start<.02)continue
    const st=c.nearest(mid),inPlatform=Math.abs(st.d-mid)<st.half
    const underground=c.tunnel(mid)
    const tube=isTube(c,mid)
    rails(b,start,end,false)
    if(han)parallelTracks(b,start,end,inPlatform)
    if(splitAt(c,mid)){
      if(!underground&&!inPlatform)b.sweep('cement',start,end,[[-2.42,-1.33],[-2.42,-.36],[2.42,-.36],[2.42,-1.33]],0xacaaa2,2,3,d=>sidingAt(c,d))
      if(!underground&&!inPlatform)b.sweep('cement',start,end,[[-2.42,-1.33],[-2.42,-.36],[2.42,-.36],[2.42,-1.33]],0xacaaa2,2,3,d=>gapAt(c,d)-sidingAt(c,d))
      rails(b,start,end,true,1)
      rails(b,start,end,true,2)
    }
    if((!underground||!tube||inPlatform)&&!(inPlatform&&st.layout==='stacked'))rails(b,start,end,true)
    if(!inPlatform){
      if(underground)tunnel(b,start,end,tube)
      else viaduct(b,start,end)
    }
  }
  for(const d of transitions)portal(b,d,isTube(c,d))
  return b.finish()
}
export function gateOfTunnel(b:Batch,d:number){
  if(b.course.tunnel(d))portal(b,d,isTube(b.course,d))
}

// All six Han River tracks use the same chainage, so decks, signals,
// contact wires and the ballast transitions meet at both abutments.
function parallelTracks(b:Batch,a:number,z:number,station:boolean){
  const c=b.course,mid=(a+z)/2
  const layout=hanLayout(c,mid)
  if(!layout)return
  const h=c.line.train.wire||4.6,deck=onHan(c,mid)
  const memo=new Map<number,number[]>()
  const roads=(d:number)=>{
    let p=memo.get(d)
    if(!p){
      const section=hanLayout(c,d)??layout
      p=[...section.positions,...hanSiding(c,d)]
      memo.set(d,p)
    }
    return p
  }
  if(!deck){
    const edges=(d:number)=>roads(d)
    const lo=(d:number)=>Math.min(...edges(d)),hi=(d:number)=>Math.max(...edges(d))
    // Sloped shoulders and shared fill under the fan of tracks.
    b.sweep(ballast(b.kit),a,z,[[-11,-14,.32],[-4,-.72,.59],[-2,-.46],[0,-.46]],0x9c937c,2.2,2,lo)
    b.sweep(ballast(b.kit),a,z,[[0,-.46],[2,-.46],[4,-.72,.59],[11,-14,.32]],0x9c937c,2.2,2,hi)
    const parts=Math.ceil((z-a)/3)
    const grass=smoothstep(185,486,Math.abs(layout.y))
    const fill=new T.Color(0x93826a).lerp(new T.Color(0x78733e),grass)
    const seed=random(Math.floor(a*137))
    for(let i=0;i<parts;i++){
      const start=a+i*(z-a)/parts,end=a+(i+1)*(z-a)/parts,d=(start+end)/2
      const left=lo(d)-2.7,right=hi(d)+2.7
      const profile:ProfilePoint[]=[[left,-.52]]
      for(let x=Math.ceil(left);x<right;x+=1.5)profile.push([x,-.52,.65+.24*Math.sin(x*1.79+d*.82)])
      profile.push([right,-.52])
      b.sweep(ballast(b.kit),start,end,profile,fill,3.55,1.48)
      if(grass<.1)continue
      const axes=roads(d)
      for(let x=left;x<right;x+=.8+seed()){
        if(axes.some(u=>Math.abs(x-u)<2.22)||seed()>.48)continue
        const count=3+seed()*6
        for(let k=0;k<count;k++){
          const h=(.08+seed()*.35)*grass
          b.box('base',d+seed()*.63,x+seed()*.59,h*.5-.54,.062,h,.125,
            seed()>.44?0x687137:0x72683b,0,seed()-.5,seed()-.5)
        }
      }
    }
  }
  for(let i=0;i<roads(mid).length;i++){
    if(i===layout.pair||i===layout.pair+1)continue
    const axis=(d:number)=>roads(d)[i]
    const anchor=i<6?(i<layout.pair?layout.pair:layout.pair+1):i<10-layout.pair?0:5
    if([a,mid,z].every(d=>Math.abs(axis(d)-roads(d)[anchor])<.026))continue
    if(!deck){
      b.sweep(ballast(b.kit),a,z,[[-1.91,-.46,.56],[-1.35,-.24],[1.35,-.24],[1.91,-.46,.56]],0xcfc6b9,1.83,2.5,axis)
    }
    for(const s of [-1,1]){
      const q=s*.751
      b.sweep('steel',a,z,[[q-.067,-.152],[q-.036,-.02],[q+.036,-.02],[q+.067,-.152]],0x7c523e,1,2.5,axis)
      b.sweep('chrome',a,z,[[q-.035,-.017],[q-.033,0],[q+.033,0],[q+.035,-.017]],0xd7ccc2,1,2.5,axis)
      if(deck)b.sweep('steel',a,z,[[q*.65-.036,-.156],[q*.65-.036,-.04],[q*.65+.036,-.04],[q*.65+.036,-.156]],0x735541,1,2,axis)
    }
    interval(a,z,.673,d=>b.box('sleeper',d,axis(d),-.21,2.35,.12,.22,deck?0x593f31:0x8f8171))
    b.sweep('steel',a,z,[[-.02,h-.015],[-.016,h+.02],[.016,h+.02],[.02,h-.015]],0x554a3d,1,2,axis)
    const height=(d:number)=>{
      const u=((d-2)%30+30)%30/30
      return h+1.1-2.55*u*(1-u)
    }
    const point=(d:number)=>b.coord(d,axis(d),height(d))
    const parts=Math.ceil((z-a)/4)
    for(let j=0;j<parts;j++)b.rod('steel',point(a+(z-a)*j/parts),point(a+(z-a)*(j+1)/parts),.017,0x49433c,.034)
    interval(a,z,5,d=>b.rod('steel',b.coord(d,axis(d),h),point(d),.014,0x55504a,.028),2)
  }
  if(deck||station)return
  hanBanks(b,a,z,roads)
  interval(a,z,30,d=>{
    const p=roads(d)
    const left=Math.min(...p)-2.64,right=Math.max(...p)+2.64
    for(const side of [left,right]){
      b.box('cement',d,side,.03,.64,.88,.61,0x8e8c80)
      for(const sign of [-1,1])b.box('steel',d,side+sign*.151,3.43,.1,6.5,.17,0x626763)
      for(let k=0;k<10;k++)b.rod('steel',b.coord(d,side-.15,.22+k*.64),b.coord(d,side+.15,.86+k*.64),.035,0x69716f,.068)
    }
    const width=right-left,n=Math.ceil(width/1.4)
    for(const y of [6.21,6.86])b.box('steel',d,(left+right)/2,y,width+.36,.079,.154,0x535c5c)
    for(let i=0;i<n;i++)b.rod('steel',b.coord(d,left+width*i/n,i%2===0?6.21:6.86),b.coord(d,left+width*(i+1)/n,i%2===0?6.86:6.21),.034,0x5d6464,.07)
    for(const x of new Set(p)){
      b.box('steel',d,x,5.45,.052,1.55,.05,0x383d39)
      b.pole('paint',d,x,5.95,.093,.44,0x554831)
      b.box('steel',d,x,h+.12,1.65,.047,.049,0x383c39)
      b.rod('steel',b.coord(d,x-.78,h+.12),b.coord(d,x-1.42,6.24),.034,0x45484a,.067)
    }
  },2)
}

function hanBanks(b:Batch,a:number,z:number,roads:(d:number)=>number[]){
  const c=b.course,h=c.track.han!,dir=c.dir
  const north=(d:number)=>(h.north-d)*dir
  const south=(d:number)=>(d-h.south)*dir
  const west=(d:number)=>dir===1?Math.max(...roads(d)):Math.min(...roads(d))
  const mid=(a+z)/2
  const seed=random(Math.floor(a*73))
  if(north(mid)>184&&north(mid)<534){
    const wall=(d:number)=>west(d)+4.6*dir
    b.sweep('cement',a,z,[[-.12,-.86],[-.12,3.07],[.12,3.07],[.12,-.86]],0xc1b9a3,3,2,wall)
    for(let i=0;i<9;i++){
      const y=.13+.35*i
      b.sweep('paint',a,z,[[-.13,y],[.13,y],[.13,y+.048],[-.13,y+.048]],i===2?0x89524b:0x88857a,1,2,wall)
    }
    interval(a,z,3.7,d=>b.box('steel',d,wall(d),1.39,.33,3.53,.13,0x797c76))
  }
  // The crossings on both banks follow the road centre lines in the
  // streets raster. The DEM lacks the decks over the tracks.
  for(const [d,width] of [[h.north-177*dir,20],[h.south+274*dir,11]]){
    if(d<a||d>=z)continue
    const p=roads(d),lo=Math.min(...p)-5,hi=Math.max(...p)+5
    const centre=(lo+hi)/2,length=hi-lo+88
    b.box('cement',d,centre,8.55,length,.64,width,0x999994)
    for(const edge of [-1,1]){
      const t=d+edge*width/2
      b.box('cement',t,centre,9.22,length,.83,.34,0xbab7ae)
      for(let i=0;i<4;i++)b.box('steel',t,centre,9.76+i*.17,length,.053,.059,0x636966)
      for(let i=-length/2;i<length/2;i+=2.4)b.box('steel',t,centre+i,9.98,.062,.69,.079,0x61686a)
    }
    for(let j=1;j<width;j+=2.13)b.box('paint',d+j-width/2,centre,7.7,length,1.11,.77,0x4f615b)
    for(const x of [lo-23,lo,hi,hi+23]){
      b.box('cement',d,x,-.34,2.21,14.1,width-.91,0x898880)
      b.box('cement',d,x,6.65,4.09,1,width-.31,0x898880)
    }
  }
  const verge=north(mid)>=0&&north(mid)<550||south(mid)>=0&&south(mid)<463
  if(!verge)return
  const duct=offset(-2.24)
  b.sweep('cement',a,z,[[-.19,-.56],[-.19,-.24],[.19,-.24],[.19,-.56]],0xb3ab9b,1.32,2,duct)
  interval(a,z,1.32,d=>b.box('rubber',d,duct(),-.235,.38,.014,.021,0x514d42))
  for(const s of [-1,1]){
    const edge=(d:number)=>s<0?Math.min(...roads(d)):Math.max(...roads(d))
    interval(a,z,1.71,d=>{
      const q=edge(d)+s*2.52
      for(let i=0;i<6;i++){
        const y=.07+seed()*.42
        b.box('base',d+seed(),q+s*seed(),y/2-.61,.072,y,.29,seed()<.65?0x6e7b37:0x7f6933,0,seed()-.5,seed()-.5)
      }
    })
  }
}

// Bridge walkways, track power and guard rails. The lower level of
// Cheongdam has no free-standing overhead portals: its hangers are cast
// into the upper roadway and the feeder trays run along the side walls.
function metroViaduct(b:Batch,a:number,z:number){
  const c=b.course,code=c.line.code,mid=(a+z)*.5
  const covered=code==='K7',dongjak=code==='K4'
  const jamsil=code==='K2'&&c.frame(mid).x>0
  const gap=gapAt(c,mid),h=c.line.train.wire||4.6
  const blue=dongjak?0x426f90:jamsil?0x396691:0x696d69
  const edge=2.61
  b.sweep('cement',a,z,[[-edge,-1.71],[-edge,-.43],[gap+edge,-.43],[gap+edge,-1.71]],covered?0x676763:0x90887c,2.5)
  for(const side of [-1,1]){
    const track=side<0?0:gap
    const x=track+side*edge
    const walk=x-side*.42
    b.sweep('cement',a,z,[[walk-.41,-.48],[walk-.41,.06],[walk+.41,.06],[walk+.41,-.48]],covered?0x75746d:0xada9a2,1.4)
    interval(a,z,1.6,d=>b.box('rubber',d,walk,.058,.81,.01,.025,0x403d32))
    const sidewall=covered?.61:dongjak?.44:.82
    b.sweep('paint',a,z,[[x-.084,-.58],[x-.084,sidewall],[x+.084,sidewall],[x+.084,-.58]],blue,1.37)
    for(const y of [sidewall+.1,sidewall+.36]){
      b.sweep('steel',a,z,[[x-.027,y-.022],[x-.027,y+.027],[x+.027,y+.027],[x+.027,y-.022]],0x848c8b,1)
    }
    interval(a,z,2.56,d=>b.box('steel',d,x,sidewall+.18,.067,.44,.065,0x6f7a7b))
    if(covered){
      for(let i=0;i<4;i++){
        const q=x-.15*side,y=.18+i*.089
        b.sweep('rubber',a,z,[[q-.04,y-.03],[q-.04,y+.03],[q+.04,y+.03],[q+.04,y-.03]],0x303534,1)
      }
      interval(a,z,15,d=>{
        b.box('steel',d,x,5.78,.36,.22,1.23,0x414845)
        b.box('dim',d,x,5.65,.22,.052,1.14,0xdbe7d8)
      },4)
    }
    for(const rail of [-1,1]){
      const u=track+rail*.498
      b.sweep('grime',a,z,[[u-.045,-.17],[u-.045,-.052],[u+.045,-.052],[u+.045,-.17]],0x714835,.81,2.4)
    }
  }
  if(covered)return
  interval(a,z,30,(d,i)=>{
    const lo=-2.46,hi=gap+2.46
    for(const s of [-1,1]){
      const x=s<0?lo:hi
      b.box('cement',d,x,.35,.54,.79,.56,0x989287)
      for(const u of [-1,1]){
        b.box('steel',d,x+u*.15,3.62,.056,6.01,.179,0x686e6c)
        b.box('steel',d+u*.145,x,3.62,.33,5.98,.036,0x707474)
      }
      for(let k=0;k<9;k++){
        const q=k%2===0?1:-1
        b.rod('steel',b.coord(d,x+q*.15,.72+k*.65),b.coord(d,x-q*.15,1.37+k*.65),.023,0x4d5558,.048)
      }
      const wire=s<0?0:gap
      const reach=wire+s*.21*(i%2===0?1:-1)
      b.rod('steel',b.coord(d,x,5.94),b.coord(d,reach,5.72),.043,0x5c605f,.073)
      b.rod('steel',b.coord(d,x,4.28),b.coord(d,reach,5.72),.046,0x5e6769,.067)
      b.rod('steel',b.coord(d,x,4.87),b.coord(d,wire,h+.083),.032,0x575956,.072)
      b.box('rubber',d,wire,5.58,.039,1.84,.039,0x4e4643)
      for(let k=0;k<5;k++)b.pole('paint',d,wire,5.82+k*.071,.118,.046,0x786657)
    }
    for(const y of [6.39,6.81])b.box('steel',d,gap*.5,y,hi-lo+.46,.083,.13,0x6d7071)
    for(let j=0;j<12;j++){
      const x=lo+(hi-lo)*j/12
      b.rod('steel',b.coord(d,x,j%2===0?6.39:6.81),b.coord(d,x+(hi-lo)/12,j%2===0?6.81:6.39),.032,0x585f61,.051)
    }
  },2)
}
