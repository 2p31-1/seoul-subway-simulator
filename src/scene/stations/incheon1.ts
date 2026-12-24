import type {Course,Platform} from '../../course.ts'
import {HALF,PI,tint,type Batch,type ProfilePoint} from '../geometry.ts'
import {canvasMap} from '../materials.ts'
import type {Apron} from '../openStation.ts'
import type {signs} from '../signs.ts'
import {stairHoles,underDeck} from '../platform-access.ts'
import {stationSurvey} from '../station-survey.ts'
import {planUnderHall} from './bridge-hall.ts'
import {gyeyangAccess} from './gyeyang-access.ts'
import {gyeyangFront} from './gyeyang-front.ts'
import {frames,seat} from './incheon2.ts'

type Labels=ReturnType<typeof signs>

// The two surface stations at the north end of Incheon Line 1. Photographs
// are linked from docs/seoul-elevated-platforms.md. Sizes are estimates.
//   shed  Gyeyang: one arched truss roof over both platforms and the tracks
//   yard  Gyulhyeon: low canopies running out from a house over the tracks
type Kind='shed'|'yard'
const kinds:Record<string,Kind>={I110:'shed',I111:'yard'}
export const incheon1=(c:Course,st:Platform):Kind|undefined=>c.line.code==='Ka'&&st.outside?kinds[st.stop.code]:undefined

const white=0xe6e7e3,mint=0x9fd0cb,green=0x1d5a43
type Section={b:Batch,st:Platform,labels:Labels,f:number,a:number,z:number,c:number,r:number}

export function incheon1Station(b:Batch,st:Platform,aprons:Apron[],labels:Labels,f:number,gap:number,a:number,z:number){
  const c=gap/2,s:Section={b,st,labels,f,a,z,c,r:aprons[1].right-c}
  // Gyeyang has its stairs below the platforms, Gyulhyeon above them.
  const below=incheon1(b.course,st)==='shed'
  underDeck(b,st.d,a,z,c-s.r,c+s.r,stairHoles(b.course,st,gap).map(([l,r])=>[c+l,c+r] as const),0x8e8f8a)
  if(below){planUnderHall(b.course,st,aprons,f);shed(s);gyeyangFront(b,st,aprons,labels,f,gap,a,z)}
  else yard(s)
}

// Round post with a lamp globe on either side.
function globes(b:Batch,d:number,x:number,y:number,r:number){
  b.rod('steel',b.coord(d-r-.3,x,y-.2),b.coord(d+r+.3,x,y-.2),.03,0xd2d4d0)
  for(const k of [-1,1])for(const [h,q] of [[-.1,.13],[.02,.18],[.14,.13]])b.pole('base',d+k*(r+.3),x,y+h,q,.12,0xf1ead8)
}
export function board(b:Batch,key:string,d:number,x:number,y:number,w:number,h:number,top:number){
  for(const j of [-.62,.62])b.box('rubber',d,x+j,(top+y)/2,.045,top-y,.045,0x2a2d30)
  b.box('rubber',d,x,y,w+.1,h+.08,.18,0x1f2226)
  for(const j of [-1,1])b.face(key,d+j*.1,x,y,w,h,j>0?PI:0)
}

// Naver blog digmon2001 223925333863 and gtree5115 224476542325; Commons
// Incheon-Rapid-Transit-1-Gyeyang-station-platform.
function shed({b,st,labels,f,a,z,c,r}:Section){
  const dir=b.course.dir,e=st.edge+c,wall=r+.16
  const survey=stationSurvey('Ka',st.stop.code)
  // The contact wire hangers are cut to this same curve.
  const y=(x:number)=>5.95+2.68*(1-(x/r)**2)
  const arc=(from:number,to:number,n:number,lift=0)=>Array.from({length:n+1},(_,i)=>{
    const x=from+(to-from)*i/n;return [c+x,y(x)+lift] as ProfilePoint
  })
  const eave=r+.72,rib=survey.beam??0xb7b3aa,n=Math.round((z-a)/7.7),bay=(z-a)/n
  for(let i=0;i<n;i++){
    const d=a+i*bay,sky=d+bay/2
    for(const [u,v] of [[d,sky-.72],[sky+.72,d+bay]]){
      b.sweep('base',u,v,arc(-eave,eave,10,.16),0xa9aeb0,1,4)
      b.sweep('base',u,v,arc(-eave,eave,10),tint(survey.ceiling??0x9d9992,1.7),1,4)
    }
    b.sweep('glass',sky-.72,sky+.72,arc(-eave,eave,10,.1),0xe6efef,1,4)
  }
  for(const s of [-1,1])b.sweep('paint',a,z,[[c+s*eave,y(eave)-.12],[c+s*eave,y(eave)+.22],[c+s*(eave+.1),y(eave)+.22]],0xc9ccca,1,6)
  // Purlins, then a shallow truss at every frame.
  for(let i=-5;i<=5;i++)b.sweep('paint',a,z,[[c+i*1.7-.04,y(i*1.7)-.01],[c+i*1.7-.04,y(i*1.7)-.12],[c+i*1.7+.04,y(i*1.7)-.12]],rib,1,7)
  frames(a+.2,z-.2,bay,d=>{
    const m=8,at=(i:number)=>-r+.55+(2*r-1.1)*i/m,low=(i:number)=>y(at(i))-.3-.5*Math.sin(PI*i/m)
    for(let i=0;i<m;i++){
      b.rod('paint',b.coord(d,c+at(i),y(at(i))-.16),b.coord(d,c+at(i+1),y(at(i+1))-.16),.075,rib)
      b.rod('paint',b.coord(d,c+at(i),low(i)),b.coord(d,c+at(i+1),low(i+1)),.055,rib)
      b.rod('paint',b.coord(d,c+at(i),i%2?y(at(i))-.16:low(i)),b.coord(d,c+at(i+1),i%2?low(i+1):y(at(i+1))-.16),.03,rib,.06)
    }
  })
  for(const s of [-1,1]){
    const x=(u:number)=>c+s*u,sill=f+.98,mid=f+2.72,head=y(wall)-.06
    b.sweep('base',a,z,[[x(wall),-1.36],[x(wall),sill],[x(wall-.2),sill],[x(wall-.2),f]],white,1,6)
    b.sweep('glass',a,z,[[x(wall),sill],[x(wall),mid]],mint,1,6)
    b.sweep('glass',a,z,[[x(wall),mid+.3],[x(wall+.12),head]],mint,1,6)
    b.sweep('base',a,z,[[x(wall+.02),mid],[x(wall-.2),mid],[x(wall-.2),mid+.3],[x(wall+.02),mid+.3]],white,1,6)
    for(const h of [sill+.04,f+1.62])b.sweep('paint',a,z,[[x(wall-.02),h-.04],[x(wall-.1),h-.04],[x(wall-.1),h+.04],[x(wall-.02),h+.04]],white,1,6)
    // A brown line runs along the grey stone in front of the doors and thin
    // dark ones cross it (#24777, #29005, #20178).
    b.sweep('paving-gloss',a,z,[[x(e+1.35),f+.004],[x(e+1.65),f+.004]],0xb39c8c,2)
    frames(a+3.8,z-3.8,bay,d=>b.sweep('paving-gloss',d-.06,d+.06,[[x(e+.02),f+.003],[x(e+1.75),f+.003]],0x8c8780,2))
    // Stainless rails run in front of a painted tile dado.
    for(const h of [.92,1.12,1.34])b.sweep('chrome',a+.4,z-.4,[[x(wall-.34),f+h-.025],[x(wall-.38),f+h],[x(wall-.34),f+h+.025]],0xc8cbcb,1,5)
    mural(b,a,z,x(wall-.21),s,f)
    frames(a,z,bay/4,(d,_next,i)=>{
      b.box('paint',d,x(wall-.05),(sill+mid)/2,.1,mid-sill,.07,white)
      b.rod('paint',b.coord(d,x(wall-.05),mid+.3),b.coord(d,x(wall+.07),head),.07,white,.1)
      if(i%2===0)b.box('steel',d,x(wall-.3),f+1.05,.2,.05,.05,0xbabdbd)
    })
    frames(a+.2,z-.2,bay,(d,_next,i)=>{
      const q=x(r-.86),top=y(r-.86)-.2
      b.pole('base',d,q,(top+f)/2,.21,top-f,0xdcdeda)
      b.pole('cement',d,q,f+.14,.36,.28,0xb5b4ae)
      b.rod('paint',b.coord(d,q,f+3.9),b.coord(d,x(r+.1),y(r)-.5),.07,rib)
      if(i%2)globes(b,d,q,f+2.95,.21)
    })
    // A single line of tubes on long hangers over the middle of the platform.
    const lamp=x((e+r)/2-.5),hang=f+3.5
    b.sweep('paint',a+1,z-1,[[lamp-.09,hang],[lamp-.06,hang+.08],[lamp+.06,hang+.08],[lamp+.09,hang]],0xe2e4e1,1,6)
    b.sweep('lamp',a+1,z-1,[[lamp-.05,hang-.035],[lamp+.05,hang-.035]],0xf4f8ff,1,6)
    frames(a+2,z-2,bay/2,d=>b.pole('steel',d,lamp,(hang+y(lamp-c))/2,.022,y(lamp-c)-hang,0xe0e1de))
    const own=(s===-1)===(st.side===-1)
    gyeyangAccess(b,st,labels,c+s*(e+r)/2,s,f)
    for(const t of [-61,-46,-23,23,46,61])seat(b,st.d+t*dir,x(r-1.5),f)
    for(const t of [-54,-31,-15.5,15.5,31,54]){
      const d=st.d+t*dir
      b.box('paint',d,x(wall-.13),f+2.02,.03,.81,1.08,0x34363a)
      b.face(labels.nameFor(!own),d,x(wall-.155),f+2.02,1.02,.75,-s*HALF)
    }
    for(const [t,led] of [[-50,true],[-27,false],[12,true],[36,false],[58,true]] as const)
      board(b,led?labels.led:own?labels.platform:labels.farPlatform??labels.platform,st.d+t*dir,x((e+r)/2-.25),f+2.7,led?2.1:2.5,led?.6:.484,y((e+r)/2-.25)-.3)
    lift(b,st.d+19.5*dir,x((e+r)/2+.25),f)
    const vend=st.d-37*dir
    b.box('paint',vend,x(r-.75),f+.92,.72,1.84,.96,0xeef0ee)
    b.box('light',vend-.08,x(r-1.12),f+1.28,.02,.86,.66,0xb9cbd6)
    b.box('paint',vend+1.02*dir,x(r-.75),f+.94,.7,1.88,.9,0x2362a4)
  }
  // Service rooms close the platform ends below the open gable.
  for(const d of [a+.1,z-.1])for(const s of [-1,1]){
    const from=e+.55,to=r+.1
    b.box('base',d,c+s*(from+to)/2,f+1.5,to-from,3,.16,0xb9bcbb)
    b.box('steel',d,c+s*(from+to)/2,f+1.5,to-from+.01,.02,.18,0x82878a)
  }
}

// Loose shapes in the four colours of the tile dado. The pattern itself is
// made up; the photographs show plants and flowers cut into large panels.
function mural(b:Batch,a:number,z:number,x:number,s:number,f:number){
  b.sweep('paint',a+.3,z-.3,[[x,f+.05],[x,f+.86]],0xe9e6dc,1.9,6)
  const tones=[0x24408e,0xe3b92c,0x3b4249,0x4c8fae,0xd77b32],n=Math.floor((z-a-2)/2.6)
  for(let i=0;i<n;i++){
    const d=a+1.6+i*2.6+(i*7%5)*.12,k=i*3%5,h=.26+(i*5%4)*.07
    b.rod('paint',b.coord(d-.42,x-s*.012,f+.16),b.coord(d+.3,x-s*.012,f+.2+h),.012,tones[k],.2+.05*(i%3))
    b.rod('paint',b.coord(d+.62,x-s*.012,f+.74),b.coord(d+.2,x-s*.012,f+.24),.012,tones[(k+2)%5],.17)
    b.box('paint',d+1.2,x-s*.008,f+.4+(i%3)*.12,.014,.2+(i%2)*.16,.3,tones[(k+1)%5])
  }
}

function lift(b:Batch,d:number,x:number,f:number){
  // About as wide as it is deep, and nearly twice a person high (#24777).
  const w=2.6,l=2.7,h=4,bars=[.06,1.04,2.02,3,h]
  for(const k of [-1,1]){
    b.box('glass',d,x+k*w/2,f+h/2,.03,h,l,0x3f8f7d)
    b.box('glass',d+k*l/2,x,f+h/2,w,h,.03,0x3f8f7d)
    for(const j of [-1,1])b.box('paint',d+k*l/2,x+j*w/2,f+h/2,.09,h,.09,0x24604f)
    for(const y of bars)b.box('paint',d+k*l/2,x,f+y,w,.06,.07,0x24604f)
    for(const y of bars)b.box('paint',d,x+k*w/2,f+y,.07,.06,l,0x24604f)
  }
  b.box('steel',d,x,f+h+.05,w+.1,.08,l+.1,0x7c8784)
  b.box('steel',d,x,f+1.1,w-.4,2.1,l-.5,0x9fa6a5)
}

// Naver blog gtree5115 224476551895; Commons ITC-Gyulhyeon_Station-Platform
// and the two views of the street front. The house spans both platforms.
const houseHalf=17.6,canopyHalf=57
function yard({b,st,labels,f,a,z,c,r}:Section){
  const dir=b.course.dir,e=st.edge+c,survey=stationSurvey('Ka',st.stop.code)
  const lo=st.d-houseHalf,hi=st.d+houseHalf,from=Math.max(a+.5,st.d-canopyHalf),to=Math.min(z-.5,st.d+canopyHalf)
  const roof=4.72,wall=r+.1
  for(const s of [-1,1]){
    const x=(u:number)=>c+s*u,own=s===-1===(st.side===-1)
    for(const [u,v] of [[from,lo],[hi,to]]){
      // Shallow corrugated roof draining to the outside wall.
      b.sweep('base',u,v,[[x(e-.1),roof+.42],[x(e-.1),roof+.62],[x(wall+.5),roof+.24],[x(wall+.5),roof+.02]],0x8e9496,1,5)
      b.sweep('base',u,v,[[x(e-.1),roof+.42,1.3],[x(wall+.5),roof+.02,1.3]],survey.ceiling??0x787a80,1,5)
      for(let q=e+.5;q<r;q+=1.05)b.sweep('paint',u,v,[[x(q-.035),roof+.36-.066*(q-e)],[x(q-.035),roof+.24-.066*(q-e)],[x(q+.035),roof+.24-.066*(q-e)]],0x9ba0a2,1,7)
      b.sweep('steel',u,v,[[x(e+.95),roof-.02],[x(e+.95),roof-.12],[x(e+1.2),roof-.12],[x(e+1.2),roof-.02]],0x858a8c,1,7)
      // White dado, small panes in the lower row and tall ones above.
      const sill=f+1.02,row=f+1.62,head=f+3.02
      b.sweep('base',u,v,[[x(wall),-1.36],[x(wall),sill],[x(wall-.18),sill],[x(wall-.18),f]],0xdddcda,1,5)
      b.sweep('glass',u,v,[[x(wall),sill],[x(wall),head]],mint,1,5)
      b.sweep('base',u,v,[[x(wall),head],[x(wall),roof+.1]],white,1,5)
      for(const h of [sill+.03,row,row+.42,head])b.sweep('paint',u,v,[[x(wall-.02),h-.035],[x(wall-.1),h-.035],[x(wall-.1),h+.035],[x(wall-.02),h+.035]],white,1,7)
      frames(u,v,1.45,d=>b.box('paint',d,x(wall-.05),(sill+head)/2,.1,head-sill,.07,white))
      frames(u+1.6,v-1.6,6.1,(d,_n,i)=>{
        // The front posts stand behind the doors, the rear ones by the wall.
        for(const [q,h] of [[e+1.02,roof+.3],[r-.62,roof+.06]]){
          b.pole('base',d,x(q),(f+h)/2,.125,h-f,survey.postColor??0xcecdcc)
          b.pole('base',d,x(q),f+.24,.17,.1,0xc3c4c3)
          b.pole('base',d,x(q),f+.1,.24,.2,0xb9babb)
        }
        b.rod('paint',b.coord(d,x(e),roof+.22),b.coord(d,x(wall),roof-.06),.15,0x9ba0a2,.11)
        if(i%3===1)seat(b,d+2.3,x(r-.55),f)
      })
      const lamp=x((e+r)/2+.1)
      b.sweep('paint',u+.4,v-.4,[[lamp-.09,roof-.1],[lamp-.06,roof-.02],[lamp+.06,roof-.02],[lamp+.09,roof-.1]],0xd9dbd8,1,7)
      for(let d=u+1;d<v-1;d+=2.4)b.box('lamp',d,lamp,roof-.13,.1,.035,1.35,0xf4f8ff)
    }
    // Uncovered ends with a wavy balustrade and lamp standards.
    for(const [u,v] of [[a,from],[to,z]]){
      if(v-u<2)continue
      b.sweep('cement',u,v,[[x(wall),-1.36],[x(wall),f+.38],[x(wall-.2),f+.38],[x(wall-.2),f]],0xbdbbb4,2,5)
      const n=Math.round((v-u)/2.4),step=(v-u)/n
      for(let i=0;i<=n;i++){
        const d=u+i*step
        b.pole('steel',d,x(wall-.1),f+.82,.035,.9,0xb4b7b8)
        if(i===n)continue
        for(let j=0;j<6;j++){
          const wave=(t:number)=>f+1.22+.1*Math.sin(PI*t),at=(t:number)=>d+step*t
          b.rod('steel',b.coord(at(j/6),x(wall-.1),wave(j/6)),b.coord(at((j+1)/6),x(wall-.1),wave((j+1)/6)),.028,0xc3c6c7)
          const m=(j+.5)/6
          b.box('steel',at(m),x(wall-.1),f+.82,.025,.78,.025,0xb4b7b8)
        }
      }
      const post=(u+v)/2,q=x(r-.75)
      b.pole('steel',post,q,f+2.1,.06,4.2,0xb9bbb9)
      globes(b,post,q,f+4.3,.12)
    }
    climb(b,st.d-7.4*dir,x(r-1.42),f,dir)
    b.face(labels.exit,st.d-8.35*dir,x(r-1.42),f+2.55,2.2,.5,dir>0?0:PI)
    b.box('rubber',st.d-8.25*dir,x(r-1.42),f+2.55,2.3,.58,.16,0x24262a)
    for(const k of [-.8,.8])b.box('rubber',st.d-8.25*dir,x(r-1.42)+k,(f+2.8+6.3)/2,.045,6.3-f-2.8,.045,0x24262a)
    // Dark green columns carry the house. Two rows clear the stair.
    for(let i=-2;i<=2;i++){
      const d=st.d+i*7.6,q=x(e+2.02)
      b.pole('paint',d,q,(f+6.3)/2,.33,6.3-f,green)
      b.pole('chrome',d,q,f+.16,.345,.32,0xb9bcba)
      if(i%2)globes(b,d,q,f+2.95,.33)
    }
    for(const t of [-46,-34,-22,22,34,46]){
      const d=st.d+t*dir
      b.box('paint',d,x(wall-.13),f+2.06,.03,.81,1.08,0x34363a)
      b.face(labels.nameFor(!own),d,x(wall-.155),f+2.06,1.02,.75,-s*HALF)
    }
    for(const t of [-41,26])board(b,labels.led,st.d+t*dir,x((e+r)/2-.15),f+2.62,2.1,.6,roof)
    for(const t of [-28,43])guide(b,st,s,st.d+t*dir,x((e+r)/2-.15),f+2.62,roof)
  }
  // Bare concrete columns between the tracks, some with an upright board.
  for(let i=-2;i<=2;i++){
    const d=st.d+i*7.6
    b.box('cement',d,c,(6.3-1.36)/2,.56,6.3+1.36,.8,0x9b9996)
    if(i%2)for(const s of [-1,1]){
      b.box('steel',d,c+s*.29,f+1.62,.03,1.02,.52,0x7f8a80)
      b.face(s===st.side?labels.pole:labels.farPole,d,c+s*.31,f+1.62,.5,1,s*HALF)
    }
  }
  house(b,st,lo,hi,c,wall,f)
  roofName(b,st,lo,hi,c,wall)
}

// Where the trains go, in white on grey towards the track, and the way out in
// black on yellow, on one hanging board (4495). The size is an estimate.
function guide(b:Batch,st:Platform,s:number,d:number,x:number,y:number,top:number){
  const {stations}=b.course,i=stations.indexOf(st),own=(s===-1)===(st.side===-1)
  const next=stations[own?i+1:i-1]?.stop,end=stations[own?stations.length-1:0].stop,w=2.9,h=.44
  const print=(left:boolean)=>{
    const key='Gyulhyeon guide '+b.course.dir+s+left
    if(!b.kit.has(key))b.kit.sign(key,canvasMap(1024,155,(p,u,v)=>{
      const half=u*.49,to=left?0:u-half,out=left?half:0
      p.fillStyle='#59626a';p.fillRect(to,0,half,v);p.fillStyle='#e8b83a';p.fillRect(out,0,u-half,v)
      p.textAlign='center';p.textBaseline='middle';p.lineWidth=9
      const arrow=(at:number,k:number,color:string)=>{
        p.strokeStyle=color;p.beginPath();p.moveTo(at-k*30,v/2);p.lineTo(at+k*30,v/2);p.moveTo(at+k*4,v/2-26);p.lineTo(at+k*30,v/2);p.lineTo(at+k*4,v/2+26);p.stroke()
      }
      const k=left?-1:1,mid=to+half/2-k*34,far=[next?.name,end.name].filter((n,j,all)=>n&&all.indexOf(n)===j).join(' ')
      p.fillStyle='#ffffff';p.font='700 47px Seoul,sans-serif';p.fillText(far,mid,v*.42,half-110)
      p.font='500 21px Seoul,sans-serif';p.fillText([next?.en,end.en].filter((n,j,all)=>n&&all.indexOf(n)===j).join('  '),mid,v*.76,half-110)
      arrow(left?48:u-48,k,'#ffffff')
      p.fillStyle='#26282b';p.font='700 62px Seoul,sans-serif';p.fillText('나가는 곳',out+(u-half)/2,v*.52,300)
      arrow(left?u-54:54,-k,'#26282b')
    }))
    b.ownSign(key)
    return key
  }
  for(const j of [-1.1,1.1])b.box('rubber',d,x+j,(top+y)/2,.03,top-y,.03,0x8d9194)
  b.box('rubber',d,x,y,w+.04,h+.04,.12,0x4a5056)
  // The track lies to the left of somebody who looks ahead from the platform on the right.
  for(const j of [-1,1])b.face(print(s*b.course.layoutSign(d)*j<0),d+j*.066,x,y,w,h,j>0?PI:0)
}

// Blue cut-out letters on a light frame along the edges of the roof. Views
// from the platform and from the street show them on an end and on a front.
function roofName(b:Batch,st:Platform,lo:number,hi:number,c:number,wall:number){
  const key='Gyulhyeon roof name',w=9.6,h=1.2,y=12.5
  if(!b.kit.has(key)){
    b.kit.sign(key,canvasMap(1024,128,(p,u,v)=>{
      p.clearRect(0,0,u,v);p.fillStyle=p.strokeStyle='#2563a0';p.lineJoin='round';p.textBaseline='middle';p.textAlign='left'
      p.font='800 118px Seoul,sans-serif'
      ;[...'귤현역'].forEach((ch,i)=>{p.lineWidth=7;p.strokeText(ch,8+i*158,68);p.fillText(ch,8+i*158,68)})
      p.font='700 66px Seoul,sans-serif';p.lineWidth=4;p.strokeText('Gyulhyeon Station',474,82,542);p.fillText('Gyulhyeon Station',474,82,542)
    }))
    b.kit.material(key).alphaTest=.48
  }
  b.ownSign(key)
  const board=(d:number,x:number,yaw:number)=>{
    const along=Math.abs(yaw)===HALF,at=(t:number,q:number)=>along?b.coord(d+t,x,q):b.coord(d,x+t,q)
    b.face(key,d,x,y,w,h,yaw)
    const back=yaw===PI?-.05:yaw===0?.05:0,side=along?-Math.sign(yaw)*.05:0
    const p=(t:number,q:number)=>{const v=at(t,q);return v.add(b.coord(d+back,x+side,q).sub(b.coord(d,x,q)))}
    for(const q of [y-.55,y+.55])b.rod('steel',p(-w/2,q),p(w/2,q),.025,0xa9b0b4)
    for(let i=0;i<=6;i++)b.rod('steel',p((i/6-.5)*w,11.58),p((i/6-.5)*w,y+.6),.025,0xa9b0b4)
  }
  board(lo-.2,c,0);board(hi+.2,c,PI)
  for(const s of [-1,1])board(st.d,c+s*(wall+.3),s*HALF)
}

// The treads rise by the outer wall towards the running direction. Their
// spacing matches the common stair, so that passengers can use it.
export function climb(b:Batch,base:number,x:number,f:number,dir:number){
  const top=7.62,w=2.14,n=Math.ceil((top-f)/.163),pitch=14.4/n
  for(let j=0;j<n;j++){
    const d=base+dir*j*pitch,h=(j+1)*(top-f)/n,thick=Math.min(h,.62)
    b.box('cement',d,x,f+h-thick/2,w,thick,pitch+.006,0xa3a29d)
    b.box('steel',d-dir*pitch*.41,x,f+h,w,.018,.05,0xcdc9bf)
  }
  for(const o of [-1,1]){
    const q=x+o*w/2
    b.rod('base',b.coord(base,q,f+.1),b.coord(base+dir*14.4,q,top-.1),.04,0xd4d4d0,.62)
    for(const h of [.34,.98])b.rod('chrome',b.coord(base,q,f+h),b.coord(base+dir*14.4,q,top+h),.034,0xd2d5d5)
    for(let i=0;i<=12;i++)b.box('steel',base+dir*14.4*i/12,q,f+.5+i/12*(top-f),.045,.96,.045,0xb0b4b4)
  }
  b.box('bumps',base-dir*.5,x,f+.013,w,.025,.4)
}

// Street front: an arcade beside the platforms, with round windows above.
function house(b:Batch,st:Platform,lo:number,hi:number,c:number,wall:number,f:number){
  const under=6.36,floor=7.12,top=11.3,n=7,bay=(hi-lo)/n,frame=0xe4e3dc,skin=0xd9d6cc,pane=0x5fa28e
  b.box('cement',st.d,c,(under+floor)/2,2*wall+.3,floor-under,hi-lo,0xa19f98)
  frames(lo+.6,hi-.6,5.6,d=>b.box('base',d,c,under-.12,2*wall,.28,.42,0x96958f))
  for(const x of [-.5,.5])for(let d=lo+1.6;d<hi-1;d+=2.4)b.box('lamp',d,c+x*(wall+st.edge+c),under-.07,.12,.05,1.35,0xf4f8ff)
  b.box('base',st.d,c,top+.14,2*wall+.8,.28,hi-lo+.7,0xb4b5b0)
  for(const s of [-1,1]){
    const q=c+s*(wall+.12),spring=f+1.55,half=bay*.38
    const p=(d:number,y:number,lift=0)=>b.coord(d,q+s*lift,y)
    b.sweep('base',lo,hi,[[q,-1.36],[q,f+.42]],skin,1,5)
    b.sweep('base',lo,hi,[[q+s*.06,floor-.5],[q+s*.12,floor-.42],[q+s*.12,floor-.2],[q+s*.06,floor-.12]],frame,1,5)
    for(let i=0;i<n;i++){
      const d=lo+(i+.5)*bay,crown=spring+half
      for(const k of [-1,1])b.quad('base',p(d+k*bay/2,f+.42),p(d+k*half,f+.42),p(d+k*half,spring),p(d+k*bay/2,spring),skin)
      b.quad('glass',p(d-half,f+.42,-.06),p(d+half,f+.42,-.06),p(d+half,crown,-.06),p(d-half,crown,-.06),pane)
      const m=8,ring=(j:number):[number,number]=>[d+half*Math.cos(PI*j/m),spring+half*Math.sin(PI*j/m)]
      for(let j=0;j<m;j++){
        const [u,y]=ring(j),[v,h]=ring(j+1)
        b.quad('base',p(u,y),p(v,h),p(v,floor-.5),p(u,floor-.5),skin)
        b.rod('paint',p(u,y,.03),p(v,h,.03),.05,frame,.12)
        if(j%2===0&&j)b.rod('paint',p(d,spring,-.02),p(u,y,-.02),.03,frame)
      }
      for(const k of [-1,1])b.quad('base',p(d+k*bay/2,spring),p(d+k*half,spring),p(d+k*half,floor-.5),p(d+k*bay/2,floor-.5),skin)
      for(const y of [f+1.02,spring])b.rod('paint',p(d-half,y,-.02),p(d+half,y,-.02),.04,frame)
      for(let j=1;j<4;j++)b.rod('paint',p(d-half+half*j/2,f+.42,-.02),p(d-half+half*j/2,spring,-.02),.03,frame)
      // Two bays have square windows, as on the photographed front.
      const y=9.3
      if(i===3||i===4)b.box('steel',d,q+s*.03,y,.08,2,bay*.74,0x33665b)
      else b.rod('steel',b.coord(d,q-s*.05,y),b.coord(d,q+s*.07,y),.92,0x33665b)
      b.box('paint',d,q+s*.08,y,.04,.06,1.8,frame);b.box('paint',d,q+s*.08,y,.04,1.8,.06,frame)
      b.box('base',d-bay/2,q+s*.05,(top+f)/2,.18,top-f,.34,frame)
    }
    b.sweep('base',lo,hi,[[q,floor-.5],[q,top]],skin,1,5)
  }
  // The gables face along the line, with a long dark window over the tracks.
  for(const d of [lo,hi]){
    b.box('base',d,c,(floor+top)/2,2*wall+.24,top-floor,.2,skin)
    b.box('steel',d,c,9.3,2*wall-3,1.9,.26,0x3c6f63)
    for(let i=-4;i<=4;i++)b.box('paint',d,c+i*(2*wall-3)/9,9.3,.08,1.9,.3,frame)
    b.box('paint',d,c,8.22,2*wall-2.6,.14,.32,frame)
  }
}
