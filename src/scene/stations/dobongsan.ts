import type {Platform} from '../../course.ts'
import type {Batch,ProfilePoint} from '../geometry.ts'
import type {Apron} from '../openStation.ts'
import type {signs} from '../signs.ts'
import {platformDetails} from '../platform-details.ts'
import {stationSurvey} from '../station-survey.ts'
import {dobongsanTransfer,irisGardenCentre} from './dobongsan-transfer.ts'

type Labels=ReturnType<typeof signs>
const HALF=Math.PI/2
const white=0xe9ebe6,steel=0xb9bab1,frame=0xa7a298,ivory=0xe3dfd2,navy=0x2f5796,green=0x4c6b2f

// OSM 201236014. One folded steel shed over two side platforms. The bay
// count and the colour order of the ridge lanterns come from two aerial
// views taken from opposite sides (docs/seoul-elevated-platforms.md).
// Heights are estimated from the platform photographs.
const bays=22
// North to south: yellow, green, blue, red, white.
const lanterns=[0xe6b72c,0x3fa287,0x2f69ad,0xc93f3d,0xe2e4de]
// u is the distance in from the outer wall, y the height over the rail.
const sill=3.35,apex=6.85,fold={u:2.3,y:6.95},ridge=10.02,slot=.78

/** Underside of the main roof between the fold and the ridge. */
function roofAt(u:number,half:number){
  if(u<fold.u)return sill+(fold.y-sill)*Math.max(0,u)/fold.u
  return fold.y+(ridge-fold.y)*(u-fold.u)/(half-fold.u)
}
/** Lower chord of the raking frames. The catenary beams stop against it. */
function chordAt(u:number,half:number){return sill-.12+(ridge-1.12-sill)*u/(half-.62)}
export const dobongsanChord=(x:number,lo:number,hi:number)=>chordAt(Math.min(x-lo,hi-x),(hi-lo)/2)
export const dobongsanInset=(y:number,lo:number,hi:number)=>(y-sill+.12)*((hi-lo)/2-.62)/(ridge-1.12-sill)

export function dobongsanStation(b:Batch,st:Platform,aprons:Apron[],labels:Labels,f:number,steps:(x:number)=>void){
  const c=b.course,a=st.d-st.half,z=st.d+st.half
  const lo=Math.min(...aprons.map(p=>p.left)),hi=Math.max(...aprons.map(p=>p.right))
  const mid=(lo+hi)/2,half=(hi-lo)/2,pitch=(z-a)/bays
  const at=(i:number)=>a+i*pitch
  const west=c.dir>0?-1:1,door=Math.floor((st.d+c.dir*17-a)/pitch)

  // Pale sheeting, purlins and the glazed ridge.
  for(const k of [-1,1]){
    const x=(u:number)=>k<0?lo+u:hi-u
    b.sweep('base',a-.3,z+.3,[[x(fold.u),fold.y],[x(half-slot),roofAt(half-slot,half)]],white)
    b.sweep('glass',a,z,[[x(half-slot),roofAt(half-slot,half)],[mid,ridge]],0xdcecef)
    for(const u of [fold.u,4.1,5.9,7.5,half-slot]){
      const y=roofAt(u,half)
      b.sweep('base',a,z,[[x(u)-.05,y-.03],[x(u)-.05,y-.2],[x(u)+.05,y-.2],[x(u)+.05,y-.03]],steel)
    }
    b.sweep('steel',a,z,[[x(fold.u-.09),fold.y-.04],[x(fold.u-.09),fold.y+.13],[x(fold.u+.06),fold.y+.13]],0xc9ccc8)
    for(const d of [a-.3,z+.3])for(const [u,v] of [[0,fold.u],[fold.u,half]]){
      b.rod('base',b.coord(d,x(u),roofAt(u,half)-.1),b.coord(d,x(v),roofAt(v,half)-.1),.17,white,.16)
    }
  }
  b.sweep('base',a,z,[[mid-.07,ridge-.02],[mid-.07,ridge+.09],[mid+.07,ridge+.09],[mid+.07,ridge-.02]],white)
  for(let i=0;i<=bays*8;i++){
    const d=at(i/8)
    for(const k of [-1,1])b.rod('base',b.coord(d,mid,ridge-.05),b.coord(d,mid+k*slot,roofAt(half-slot,half)-.05),.035,steel)
  }

  for(let i=0;i<=bays;i++)raking(b,at(i),lo,hi,mid,half)
  bracing(b,at,lo,hi,half)
  for(let i=0;i<bays;i++){
    const d=at(i+.5),color=lanterns[(c.dir>0?i:bays-1-i)%lanterns.length]
    lantern(b,d,mid,color)
    for(const k of [-1,1])gable(b,at(i),at(i+1),k<0?lo:hi,k)
  }

  for(const {left,right,fence} of aprons){
    const k=fence||(left>0?1:-1),wall=k<0?left:right
    const detail=platformDetails(c.line.code,st.stop.code,k===1?c.dir:-c.dir)
    side(b,st,a,pitch,wall,k,f,k===west?door:-1,labels,detail.bench??0xa8703f)
    ends(b,a,z,left,right,f)
    steps((left+right)/2)
  }
  b.sweep('cement',a,z,[[lo,-1.36],[lo,-.42],[hi,-.42],[hi,-1.36]],0x767771,2.2)
  irisGardenCentre(b,c.surfaceLevel(st.d))
  passage(b,st,at(door+.5),west<0?lo:hi,west,f,pitch,labels)
}

/** One frame: wall post, raking lower chord, rafter and the web between them. */
function raking(b:Batch,d:number,lo:number,hi:number,mid:number,half:number){
  const color=stationSurvey(b.course.line.code,'710').beam??steel
  for(const k of [-1,1]){
    const x=(u:number)=>k<0?lo+u:hi-u
    const p=(u:number,y:number)=>b.coord(d,x(u),y)
    const roof=(u:number)=>p(u,roofAt(u,half)-.13),chord=(u:number)=>p(u,chordAt(u,half))
    b.box('base',d,x(.2),(sill+1.12)/2,.3,sill-1.12,.32,color)
    b.box('base',d,x(.34),sill-.16,.5,.46,.09,color)
    b.rod('base',chord(.1),chord(half-.62),.15,color,.24)
    b.rod('base',roof(.08),roof(fold.u),.1,color,.17)
    b.rod('base',roof(fold.u),roof(half),.1,color,.17)
    const nodes=[[fold.u,1.5],[fold.u,3.5],[4.9,3.5],[4.9,6.1],[7.3,6.1],[7.3,half-.7]]
    for(const [u,v] of nodes)b.rod('base',roof(u),chord(v),.052,color,.1)
  }
  b.rod('base',b.coord(d,mid,ridge-.1),b.coord(d,mid,ridge-1.2),.06,color,.12)
  b.box('base',d,mid,ridge-1.14,1.5,.2,.2,color)
}

/** Members between the frames. Photographs show the roof plane crossed by
 * diagonals from every post, a lighter rafter halfway and webs lengthwise. */
function bracing(b:Batch,at:(i:number)=>number,lo:number,hi:number,half:number){
  const color=stationSurvey(b.course.line.code,'710').beam??steel
  for(const k of [-1,1]){
    const p=(i:number,u:number,y:number)=>b.coord(at(i),k<0?lo+u:hi-u,y)
    const roof=(i:number,u:number)=>p(i,u,roofAt(u,half)-.3),chord=(i:number,u:number)=>p(i,u,chordAt(u,half)+.08)
    for(let i=0;i<bays;i++){
      for(const j of [i,i+1]){
        b.rod('base',roof(j,fold.u),roof(i+.5,half-slot-.1),.085,color,.17)
        b.rod('base',chord(j,4.9),roof(i+.5,4.9),.05,color,.1)
      }
      b.rod('base',roof(i+.5,fold.u),roof(i+.5,half),.07,color,.15)
      b.rod('base',chord(i,4.9),chord(i+1,4.9),.06,color,.12)
      b.rod('base',chord(i,7.3),chord(i+1,7.3),.06,color,.12)
    }
  }
}

/** Coloured pyramid astride the ridge. The faces also show from below. */
function lantern(b:Batch,d:number,mid:number,color:number){
  const r=1.24,low=ridge-.52,top=b.coord(d,mid,ridge+1.18)
  const corner=(t:number,q:number)=>b.coord(d+t*r,mid+q*r,low)
  const ring=[corner(-1,-1),corner(1,-1),corner(1,1),corner(-1,1)]
  for(let i=0;i<4;i++)b.quad('paint',ring[i],ring[(i+1)%4],top,top,color)
  for(const p of ring)b.rod('base',p,top,.035,0xd8dad4)
}

/** Folded dormer over one bay, with the diamond glazing below its hood. */
function gable(b:Batch,start:number,end:number,wall:number,k:number){
  const d=(start+end)/2,out=wall+k*.34,inner=wall-k*fold.u
  const tip=b.coord(d,out,apex+.1),back=b.coord(d,inner,fold.y)
  for(const [e,s] of [[start,1],[end,-1]] as const){
    const foot=b.coord(e,out,sill+.06),crease=b.coord(e,inner,fold.y)
    b.quad('base',foot,tip,back,back,white)
    b.quad('base',foot,back,crease,crease,white)
    b.rod('base',b.coord(e+s*.06,out,sill+.02),tip,.1,white,.3)
  }
  const reach=(end-start)/2-.36,base=sill+.12,h=apex-base-.24
  const p=(t:number,v:number)=>b.coord(d+t*reach,wall,base+v*h)
  b.quad('glass',p(-1,0),p(1,0),p(0,1),p(0,1),0x7fa9cf)
  b.rod('base',p(-1,0),p(1,0),.06,frame,.13)
  const cells=5
  for(const s of [-1,1])for(let j=0;j<cells;j++){
    const t=-1+2*j/cells
    b.rod('base',p(s*t,0),p(s*(t+1)/2,(1-t)/2),.045,frame,.11)
  }
}

/** Tiled wall, blue wayfinding strip and the row of sliding windows. */
function side(b:Batch,st:Platform,a:number,pitch:number,wall:number,k:number,f:number,door:number,labels:Labels,seat:number){
  const c=b.course,at=(i:number)=>a+i*pitch,face=wall-k*.15
  const low=(d:number)=>c.surfaceLevel(d)-c.frame(d).y-.4
  const strip=(key:string,u:number,v:number,points:ProfilePoint[],color:number,tile=1)=>b.sweep(key,u,v,points,color,tile)
  for(const [u,v] of door<0?[[0,bays]]:[[0,door],[door+1,bays]]){
    if(v<=u)continue
    strip('base',at(u),at(v),[[face,f+.1],[face,f+1.02]],0xece9df)
    for(let j=1;j<4;j++)strip('base',at(u),at(v),[[face-k*.004,f+.1+j*.23-.006],[face-k*.004,f+.1+j*.23+.006]],0x77736b)
    // Quarter-metre square tiles. Flat joints cost two triangles each.
    for(let d=at(u)+.25;d<at(v)-.1;d+=.25){
      const p=(t:number,y:number)=>b.coord(d+t,face-k*.004,y)
      b.quad('base',p(-.006,f+.1),p(.006,f+.1),p(.006,f+1.02),p(-.006,f+1.02),0x77736b)
    }
    strip('rubber',at(u),at(v),[[face-k*.02,f],[face-k*.02,f+.11]],0x35363a)
    strip('paint',at(u),at(v),[[face-k*.03,f+1.02],[face-k*.03,f+1.24]],navy)
    strip('base',at(u),at(v),[[face-k*.07,f+1.24],[face-k*.07,f+1.32],[wall+k*.05,f+1.32]],0xc8c3b4)
    strip('base',at(u),at(v),[[wall+k*.05,f+1.32],[wall+k*.05,-1.4]],ivory)
    strip('glass',at(u),at(v),[[wall,f+1.32],[wall,sill-.22]],0xb6cbd0)
    for(let i=u;i<v;i++)for(let j=0;j<6;j++){
      const d=at(i)+pitch*(j+.5)/6
      b.box('base',d-pitch/12,wall,(f+1.32+sill-.22)/2,.12,sill-f-1.54,j%2?.07:.15,0xcfcabb)
    }
  }
  strip('base',a,at(bays),[[wall-k*.09,sill-.24],[wall-k*.09,sill+.12],[wall+k*.09,sill+.12],[wall+k*.09,sill-.24]],0xd6d2c5)
  // Continuous pale outer wall below the platform, down to the ground.
  b.sweep('base',a,at(bays),[[wall+k*.05,-1.4],[wall+k*.05,0]],0xd9cdbb,1,3.2,undefined,undefined,false,undefined,0,(d,_,h)=>h?low(d):h-1.4)
  for(let i=0;i<=bays;i++){
    const d=at(i),g=low(d)
    b.box('base',d,wall+k*.12,(sill+g)/2,.17,sill-g,.13,0xb3aa9c)
  }
  for(let i=0;i<bays;i++){
    const d=at(i+.5),inside=face-k*.04
    b.pole('steel',d,wall-k*2.25,f+4.42,.016,1.9,0x6d716e)
    b.pole('base',d,wall-k*2.25,f+3.56,.09,.16,0x8c8f8b)
    b.pole('base',d,wall-k*2.25,f+3.45,.2,.09,0xc9cbc5)
    b.pole('lamp',d,wall-k*2.25,f+3.4,.165,.05,0xfff3dc)
    if(i===door||Math.abs(d-st.d)<8.4)continue
    const slot=i%4
    if(slot===1){
      b.face(labels.nameFor(-k===st.side),d,wall-k*.2,f+2.64,1.34,1.12,-k*HALF)
    }else if(slot===2){
      b.box('base',d,face-k*.3,f+.44,.44,.07,2.7,seat)
      b.box('base',d,face-k*.07,f+.78,.05,.2,2.7,seat)
      for(const t of [-1.05,0,1.05])b.box('steel',d+t,face-k*.28,f+.21,.34,.42,.06,0x4e5355)
    }else if(slot===3){
      b.box('steel',d,inside,f+.57,.09,.82,1.16,0x7b7672)
      b.pole('paint',d-.3,inside-k*.05,f+.74,.09,.09,0xb52a26)
      b.pole('paint',d+1.05,face-k*.17,f+.27,.075,.5,0xb92d27)
    }else{
      b.box('paint',d,inside,f+1.72,.13,.42,.32,0xd9a726)
      b.box('paint',d+.62,inside,f+2.02,.1,.36,.36,0xbe3431)
    }
  }
  // Hanging signs follow the platform of the simulated train.
  if(k>0)return
  for(let i=3;i<bays;i+=5){
    const d=at(i)+.45,screen=i%2===0,x=wall-k*2.9
    if(Math.abs(d-st.d)<8.4)continue
    b.box('rubber',d,x,f+2.78,screen?2.5:3.3,screen?.72:.46,.15,0x23272a)
    for(const s of [-1,1]){
      b.face(screen?labels.led:labels.platform,d+s*.081,x,f+2.78,screen?2.4:2.2,screen?.66:.44,s>0?Math.PI:0)
      b.box('steel',d,x+s*.95,f+3.6,.04,1.3,.04,0x767b79)
    }
    b.box('steel',d,x,f+4.22,3.6,.09,.09,0xa6a69e)
  }
}

function ends(b:Batch,a:number,z:number,left:number,right:number,f:number){
  const x=(left+right)/2,w=right-left
  for(const d of [a,z]){
    b.box('cement',d,x,(f-.51)/2,w,f+.51,.16,0x777875)
    b.box('granite',d,x,f-.085,w,.161,.18,0xc9ccc8)
    for(const y of [.22,.68,1.14])b.box('steel',d,x,f+y,w,.045,.045,0xa9adab)
    for(let j=0;j<=5;j++)b.box('steel',d,left+.05+j*(w-.1)/5,f+.58,.05,1.16,.06,0xa9adab)
  }
}

// Level transfer passage to the Line 1 platforms on the Dobong hill side.
// The width is one bay. It meets the covered ramp beside the Line 1 tracks.
function passage(b:Batch,st:Platform,d:number,wall:number,k:number,f:number,pitch:number,labels:Labels){
  const c=b.course,start=b.coord(d,wall,f)
  const end=dobongsanTransfer(b,c.surfaceLevel(st.d),start,start.y)
  const reach=Math.hypot(end.x-start.x,end.z-start.z),x=wall+k*reach/2,w=pitch-.5,top=f+2.72
  const ground=c.surfaceLevel(d)-c.frame(d).y
  b.box('cement',d,x,(f+ground)/2-.1,reach,f-ground,w,0xcfc6b6)
  b.box('granite',d,x,f-.04,reach,.1,w,0xb9b5ad)
  b.box('bumps',d,wall-k*.1,f+.012,.34,.024,w-1.4)
  b.box('base',d,x,top+.13,reach,.26,w+.5,0xe0e2dd)
  for(const s of [-1,1]){
    const q=d+s*w/2
    b.box('base',q,x,f+.5,reach,1,.16,0xd8d5cb)
    b.box('glass',q,x,(f+1+top)/2,reach,top-f-1,.05,0x9fbfcb)
    for(let j=0;j<=6;j++)b.box('base',q,wall+k*(.1+j*(reach-.2)/6),(f+1+top)/2,.12,top-f-1,.13,0xe3e4df)
    b.box('strip',d+s*1.3,x,top-.03,reach-1,.04,.1,0xf6f7ee)
  }
  b.box('paint',d,wall-k*.12,top-.3,.13,.44,3.5,navy)
  b.face(labels.exit,d,wall-k*.2,top-.3,1.8,.4,-k*HALF)
  b.box('base',d,wall,top+.06,.24,.24,pitch,0xd6d2c5)
  b.box('paint',st.d,wall+k*.3,sill-.42,.05,.1,2*st.half,green)
}
