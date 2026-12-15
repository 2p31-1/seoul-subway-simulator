import * as T from 'three'
import type {Course} from '../course.ts'
import type {LightMode} from './materials.ts'
import {skylineFog} from './seoul-landmarks.ts'
import {mirrorLayer} from './seoul-facades.ts'
import {spans} from './bridges.ts'
import {deckLevel,deckOffset,hanSpans,type HanSpan} from './han-crossings.ts'
import {donghoPiers,donghoTruss} from './dongho-truss.ts'

const axis=new T.Vector3(1,0,0)
const pale=0xc0bbb0,concrete=0xaba89e,shadow=0x696967,steel=0x697178
const sides=[-1,1]
type Model={mesh:T.InstancedMesh,day:number[],lights:number[],coarse:boolean,mode?:LightMode}

// Shore piers in metres from the even-span layout. A lateral sweep over
// the projected seoul-streets rows found several bank roads under the
// default supports. Shift these along the bridge axis to the nearest
// clear shoulder. A null entry leaves the abutment over a junction open.
const pierShift:Record<string,Record<number,number|null>>={
  '방화대교':{15:-50},'마곡대교':{17:1},'가양대교':{2:4,21:-22},
  '월드컵대교':{16:-34},'성산대교':{1:14,15:3},
  '양화대교 북단':{0:11},'양화대교 남단':{8:6},'당산철교':{0:null,1:8,25:-13},
  '서강대교':{4:-9,5:3},'마포대교':{1:6},'원효대교':{0:9,18:-9},
  '한강철교':{0:35},'동작대교':{0:21,4:-3,5:-9},'한남대교':{25:23},
  '성수대교':{2:-12,10:-8},
  '영동대교':{1:-7,18:2},'청담대교':{0:null,1:6,6:-26,19:2,20:1},
  '잠실대교':{1:8,24:9},'잠실철교':{0:1,30:-8},'올림픽대교':{0:33,18:-9},
  '천호대교':{1:-24,19:-14,21:-14},'광진교':{1:-15}
}

// Build each crossing once in its local frame. A single instanced draw
// contains the roadway, piers, lamps, arch ribs, truss panels and stays.
// The +X axis runs from station 0 at the first abutment to the other bank.
function model(s:HanSpan,geometry:T.BoxGeometry,material:T.MeshBasicMaterial,coarse:boolean):Model{
  const {name,length:L,width:W,colour,light,spans:n}=s
  const fasciaLight=name==='동호대교'?0x3f70ff:light
  const step=L/n
  const matrices:T.Matrix4[]=[],day:number[]=[],lights:number[]=[]
  const start=new T.Vector3(),end=new T.Vector3(),rotation=new T.Quaternion(),scale=new T.Vector3()
  const level=(d:number)=>deckLevel(s,d/L)
  function member(a:number,q:number,y:number,b:number,r:number,z:number,
                  w:number,h:number,col:number,lit=0){
    start.set(a,level(a)+y,q+deckOffset(s,a))
    end.set(b,level(b)+z,r+deckOffset(s,b))
    const length=start.distanceTo(end)
    if(length<.001)return
    start.lerp(end,.5)
    rotation.setFromUnitVectors(axis,end.sub(start).normalize())
    matrices.push(new T.Matrix4().compose(start,rotation,scale.set(length,h,w)))
    day.push(col);lights.push(lit)
  }
  function bar(a:number,b:number,q:number,y:number,w:number,h:number,col:number,lit=0,endY=y){
    let d=a,height=y
    // Overlap the end faces at bends to avoid daylight along the outside
    // of the curve, particularly on Dongjak's northern approach.
    if(s.curve)for(const p of s.curve){
      if(p.d<=a+.01||p.d>=b-.01||p.d===0||p.d===L)continue
      const mid=y+(endY-y)*(p.d-a)/(b-a)
      member(d,q,height,p.d+Math.min(2,w*.1),q,mid,w,h,col,lit)
      d=p.d-Math.min(2,w*.1);height=mid
    }
    member(d,q,height,b,q,endY,w,h,col,lit)
  }
  function post(d:number,q:number,base:number,top:number,w:number,depth:number,col:number,lit=0){
    member(d,q,base,d,q,top,w,depth,col,lit)
  }
  // Three crossed sections approximate the circular Hannam piers in
  // the same draw as the rectangular decks and the rest of the bridge.
  function column(d:number,q:number,base:number,top:number,r:number,col:number){
    for(let i=0;i<3;i++){
      post(d,q,base,top-i*.008,r*1.73,r,col)
      if(i)matrices[matrices.length-1].compose(start,rotation.multiply(
        new T.Quaternion().setFromAxisAngle(axis,i*Math.PI/3)),scale)
    }
  }
  function deck(a:number,b:number,q:number,width:number,y:number,endY=y){
    const strip=(r:number,offset:number,w:number,h:number,col:number,lit=0)=>
      bar(a,b,r,y+offset,w,h,col,lit,endY+offset)
    // Asphalt and traffic markings in loaded road tiles sit just above
    // this continuous slab. Keep the fascias visible outside the lanes.
    if(coarse){
      // The lit parapet alone is sub-pixel beyond about 2 km. Include
      // reflected light on the girder to retain a continuous silhouette.
      strip(q,-.86,width,2.65,colour,0x625249)
      for(const sign of sides)strip(q+sign*width/2,-.21,.56,1.62,pale,fasciaLight)
      return
    }
    strip(q,-.48,width,.82,0x56585a)
    strip(q,-1.48,width-.85,1.42,colour)
    for(const sign of sides){
      const r=q+sign*(width/2-.18)
      strip(r,.25,.37,.71,pale)
      strip(r,-.69,.65,1.16,colour,fasciaLight)
      strip(r-sign*.49,-2.1,.64,.29,shadow)
    }
  }
  const tied=name==='한강대교 남단'
  const cheongdam=name==='청담대교'
  const train=name==='동호대교'||name==='동작대교'||name==='잠실철교'||
    name==='당산철교'||name==='마곡대교'||cheongdam
  const mixed=name==='동호대교'||name==='동작대교'
  const twin=tied||name==='한강대교 북단'
  const cable=name==='올림픽대교'||name==='월드컵대교'
  const arch=name==='서강대교'||name==='양화대교 북단'||name==='구리암사대교'||name==='방화대교'
  if(mixed&&!coarse){
    // Dongho has an 11 m railway down the centre and 10.5 m per
    // carriageway. The railhead is about 0.6 m below the roads at Oksu.
    const road=(W-11)/2
    deck(0,L,0,11,-1.015)
    for(const side of sides)deck(0,L,side*(5.5+road/2),road,0)
  }else if(twin){
    for(const side of sides)deck(0,L,side*12.9,W-25.8,0)
  }else if(name==='한강철교'&&!coarse){
    // Separate steel bridges on either side of the newer D tracks.
    for(const q of [-21,-7,7,21])deck(0,L,q,12,0)
  }else{
    const join=name==='양화대교 북단'||name==='양화대교 남단'?3:0
    deck(-join,L+join,0,W,0)
  }
  if(cheongdam)deck(0,L*.92,0,W,8.7)
  if(name==='반포대교'){
    // Seoul Future Heritage 292: the lower, 18 m wide Jamsu crossing
    // gained its navigation hump in 1986. Align the crown with the
    // simulated ferry channel. Rise and gradient are visual estimates.
    const centre=step*9.5,radius=step*3
    const lower=(d:number)=>9.35+3.15*(1+Math.cos(Math.PI*Math.min(1,Math.abs(d-centre)/radius)))-level(d)
    const ends=[0,...Array.from({length:13},(_,i)=>centre-radius+i*step/2),L]
    for(let i=1;i<ends.length;i++){
      const a=ends[i-1],b=ends[i]
      deck(a-.13,b+.13,0,18,lower(a),lower(b))
    }
  }

  // Avoid a pier in either of the two Gyeongwon Line clearance envelopes.
  function pier(d:number){
    const foot=3.6-level(d),head=-2.12
    if(coarse){
      post(d,0,foot,head,W*.69,4.1,concrete)
      if(cheongdam)post(d,0,0,6.67,3.5,2.7,pale)
      return
    }
    bar(d-2.6,d+2.6,0,head-.74,W-.56,1.55,concrete)
    const legs=name==='원효대교'||name==='광진교'
    if(legs){
      for(const side of sides){
        const q=side*W*.23
        for(const sign of sides)member(d,q,foot,d+sign*9,q,head,2.6,3.6,concrete)
      }
    }else if(cheongdam){
      for(const side of sides){
        member(d,side*2.3,foot,d,side*(W/2-2),head,2.85,3.5,concrete)
        post(d,side*(W/2-.7),-.1,6.65,1.3,2.3,pale)
      }
    }else if(name==='동호대교'&&d>210&&d<1050){
      for(const q of [-10.75,0,10.75]){
        post(d,q,foot,head-1,3.6,3.2,concrete)
        for(const sign of sides)
          member(d,q,head-4.9,d,q+sign*3.73,head-1.31,2.84,2.9,concrete,0x775328)
      }
    }else if(name==='한남대교'){
      for(const q of [-.31,0,.31]){
        column(d,q*W,foot,head-1,2,concrete)
        column(d,q*W,foot,foot+2.96,3.1,shadow)
      }
    }else if(twin){
      for(const side of sides){
        const q=side*12.9
        bar(d-2.2,d+2.2,q,(head+foot)/2,12.2,head-foot,concrete)
        bar(d-2.5,d+2.5,q,foot+1.74,13.2,3.9,shadow)
      }
    }else{
      const columns=W>30?[-.31,0,.31]:W>16?[-.29,.29]:[0]
      for(const q of columns)post(d,q*W,foot,head-1,Math.min(W*.38,4.4),3.3,concrete)
    }
  }
  const archHalf=name==='방화대교'||name==='구리암사대교'?90:name==='서강대교'?75:56
  // Separate the northern Dongho support from Ttukseom-ro below Oksu.
  if(name==='동호대교')for(const d of donghoPiers)pier(d)
  else for(let i=0;i<=n;i++){
    const shift=pierShift[name]?.[i]
    if(shift===null)continue
    const d=i*step+(shift??0)
    if(name==='한남대교'&&i>0&&d<127)continue
    if(cable&&Math.abs(d-L/2)<162||arch&&Math.abs(d-L/2)<archHalf+22)continue
    if(name==='동작대교'&&Math.abs(i-n/2)<3&&(i-n/2)%2===0)continue
    pier(d)
  }
  if(arch)for(const side of sides)pier(L/2+side*archHalf)

  function rib(a:number,b:number,q:number,rise:number,col:number,base=.35){
    const pieces=coarse?6:12
    const at=(i:number)=>a+(b-a)*i/pieces
    const y=(i:number)=>base+4*rise*i*(pieces-i)/pieces**2
    for(let i=0;i<pieces;i++){
      member(at(i),q,y(i),at(i+1),q,y(i+1),1.31,1.48,col,light)
      if(i&&!coarse)post(at(i),q,base<0?base+rise:base,y(i),.37,.44,col)
    }
  }
  if(tied)for(let i=0;i<n;i++){
    for(const side of sides){
      for(const offset of coarse?[side*7.1]:[-7.1,7.1])rib(i*step,(i+1)*step,side*12.9+offset,11.8,colour)
      if(coarse)continue
      // Cross-bracing between the ribs is visible from the neighbouring
      // Line 1 railway. Leave the portal near the carriageways clear.
      const q=side*12.9
      const height=(j:number)=>.35+11.8*j*(12-j)/36
      for(let j=3;j<=9;j++){
        const d=(i+j/12)*step,y=height(j)
        member(d,q-7.1,y,d,q+7.1,y,.52,.68,colour)
        if(j<9)member(d,q+(j%2?7.1:-7.1),y,d+step/12,q+(j%2?-7.1:7.1),height(j+1),.37,.41,colour)
      }
    }
  }
  if(name==='동작대교')for(const side of sides)
    for(let i=-3;i<3;i+=2)rib(L/2+i*step,L/2+(i+2)*step,side*5.4,10.65,colour)
  if(name==='성산대교')for(const side of sides)for(let i=0;i<n;i++){
    // A shallow reverse arch below the deck is the distinctive profile.
    const q=side*(W/2-1)
    rib(i*step,(i+1)*step,q,5.4,colour,-7.6)
    if(!coarse)post(i*step,q,-7.6,-2,1.28,1.46,colour)
  }
  if(arch){
    const half=archHalf
    for(const side of sides){
      const q=side*(W/2-1.1)
      if(name==='서강대교'){
        // Inward-leaning red ribs, with no floodlighting near Bamseom.
        const t=(j:number)=>j*(10-j)/25
        const offset=(j:number)=>q+(side*2-q)*t(j)
        for(let j=0;j<10;j++){
          const d=L/2-half+j*half*.2
          member(d,offset(j),t(j)*29,d+half*.2,offset(j+1),t(j+1)*29,2.6,3.6,0xbc432a)
          if(j&&!coarse)member(d,q,.16,d,offset(j),t(j)*29,.32,.4,steel)
        }
      }else rib(L/2-half,L/2+half,q,name==='방화대교'?39:name==='양화대교 북단'?21:26,
        name==='양화대교 북단'?0xd4d6ce:colour)
    }
  }

  function truss(offset:number,a:number,b:number,panels:number,base:number,h:number,col:number){
    if(coarse)panels=2*Math.ceil(panels/6)
    bar(a,b,offset,base+h,.96,1.14,col,light)
    for(let i=0;i<panels;i++){
      const d=a+(b-a)*i/panels,next=a+(b-a)*(i+1)/panels
      member(d,offset,base+(i%2?h:0),next,offset,base+(i%2?0:h),.79,.91,col,light)
      if(i%2===0&&!coarse)post(d,offset,base,base+h,.74,.84,col)
    }
    post(b,offset,base,base+h,.74,.84,col)
  }
  if(name==='성수대교'||name==='마곡대교'){
    for(const side of sides)truss(side*(W/2-1.5),step,L-step,(n-2)*6,-2,-5.8,colour)
  }
  if(name==='동호대교')donghoTruss((a,x,y,b,u,v,w,h,col)=>{
    member(a,x,y-.66,b,u,v-.66,w,h,col,light)
  },coarse)
  if(name==='한강철교')for(const side of sides){
    truss(side*26,0,L,n*6,.35,8.7,0x556f64)
    if(!coarse)truss(side*12,0,L,n*6,.35,9.8,0x646e74)
  }
  if(train&&!coarse){
    const base=mixed?-1.015:0
    for(const side of sides){
      const q=side*2.16
      bar(0,L,q,base+.05,3.95,.39,0x7a7168)
      for(const r of [-.75,.75])bar(0,L,q+r,base+.32,.15,.19,0x373c41)
    }
    const bays=Math.ceil(L/47)
    for(let i=0;i<=bays;i++){
      const d=i*L/bays
      for(const side of sides)post(d,side*4.59,base,6.36,.21,.26,steel)
      member(d,-4.7,6.36,d,4.7,6.36,.26,.27,steel)
    }
    for(const side of sides)bar(0,L,side*2.16,5.61,.087,.087,0x343739)
  }

  if(cable){
    const olympic=name==='올림픽대교'
    const H=olympic?88:100,top=H+5.7-level(L/2),lean=olympic?0:-H*.2126
    const centre=L/2
    // Four legs and twelve stays on each side of the Olympic cauldron.
    for(const side of sides){
      pier(centre+side*145)
      if(olympic){
        for(const face of sides)member(centre+side*15,face*15,5.7-level(centre),
          centre+side*3,face*3,top,3.24,3.6,pale,light)
      }else member(centre,side*2,5.7-level(centre),centre+lean,side*.7,top,3.2,4.5,pale,light)
      for(let i=1;i<=12;i++)
        member(centre+side*(18+i*10.5),0,.2,centre+lean*(.63+i*.025),0,
          top*(.63+i*.025),.56,.58,pale,light)
    }
    if(olympic){
      bar(centre-6,centre+6,0,top+1,12,4,steel,0xcac6ba)
      for(let i=-2;i<=2;i++)
        member(centre+2*i,0,top,centre+3*i,0,top+14-Math.abs(i)*3,2.5,3,0xb0986b,0xffba61)
    }
  }

  if((!train||cheongdam)&&!coarse){
    const y=cheongdam?8.7:0,limit=cheongdam?.92:1
    const count=Math.floor(L*limit/45)
    for(let i=0;i<count;i++){
      const d=L*limit*(i+.5)/count
      if(name==='한남대교'&&d<350||name==='서강대교'&&Math.abs(d-L/2)<81)continue
      for(const side of sides){
        const q=side*(W/2-.49)
        post(d,q,y,y+8.6,.26,.29,steel)
        member(d,q,y+8.5,d,q-side*2.7,y+8.5,.44,.49,pale,0xffd695)
      }
    }
  }

  const mesh=new T.InstancedMesh(geometry,material,matrices.length)
  mesh.name=s.name
  mesh.position.set(s.a[0],0,s.a[1])
  mesh.rotation.y=-Math.atan2(s.dz,s.dx)
  mesh.layers.enable(mirrorLayer)
  matrices.forEach((m,i)=>mesh.setMatrixAt(i,m))
  mesh.computeBoundingSphere()
  return {mesh,day,lights,coarse}
}

function illuminate(m:Model,mode:LightMode){
  if(mode===m.mode)return
  m.mode=mode
  const color=new T.Color(),lit=new T.Color()
  for(let i=0;i<m.day.length;i++){
    color.setHex(m.day[i])
    if(mode!=='day'){
      color.multiplyScalar(mode==='dusk'?.42:.078)
      if(m.lights[i]){
        lit.setHex(m.lights[i])
        color.add(lit.multiplyScalar(mode==='dusk'?.49:1.4))
      }
    }
    m.mesh.setColorAt(i,color)
  }
  if(m.mesh.instanceColor)m.mesh.instanceColor.needsUpdate=true
}

// The main route uses its detailed track and supports here. Share this
// lookup with distant track ribbons so only one model occupies a span.
export function hanBridgeModels(c:Course,water:ReturnType<typeof spans>){
  const active=new Map<HanSpan,typeof water[number]>()
  for(const s of hanSpans){
    if(s.rail==='K1'?!c.track.han:s.rail!==c.line.code)continue
    const match=water.find(q=>{
      const p=c.frame(q.mid)
      return Math.hypot(p.x-s.x,p.z-s.z)<(s.name==='방화대교'?2100:570)
    })
    if(match)active.set(s,match)
  }
  return active
}

export class FarBridges{
  private group=new T.Group()
  private decks=new Map<HanSpan,Model>()
  private active:ReturnType<typeof hanBridgeModels>
  private geometry=new T.BoxGeometry()
  private material=new T.MeshBasicMaterial({vertexColors:true})
  constructor(scene:T.Scene,c:Course){
    const normal=this.geometry.getAttribute('normal')
    const face=new T.BufferAttribute(new Float32Array(normal.count*3),3)
    for(let i=0;i<normal.count;i++){
      const f=normal.getY(i)>0?1:normal.getY(i)<0?.42:normal.getZ(i)>0?.86:.71
      face.setXYZ(i,f,f,f)
    }
    this.geometry.setAttribute('color',face)
    this.material.customProgramCacheKey=()=> 'far-han-bridges'
    this.material.onBeforeCompile=shader=>{
      shader.fragmentShader=shader.fragmentShader.replace('#include <fog_fragment>',skylineFog)
    }
    this.group.name='Han bridge silhouettes'
    scene.add(this.group)
    this.active=hanBridgeModels(c,spans(c))
  }
  update(x:number,z:number,mode:LightMode,visible:boolean,d?:number){
    this.group.visible=visible
    if(!visible)return
    for(const s of hanSpans){
      const detail=this.active.get(s)
      // The same limits as Rivers.update, including the discontinuous
      // sections on K2. The player can see one bridge from the other.
      const near=detail&&(d===undefined||detail.a<d+2160&&detail.b>d-2160)
      let m=this.decks.get(s)
      const dist=(x-s.x)**2+(z-s.z)**2
      if(near||dist>(12000+s.length/2)**2){
        if(m)m.mesh.visible=false
        continue
      }
      // The 240 m margin avoids switching back and forth on bends.
      const coarse=dist>(m?.coarse?1840:2080)**2
      if(!m||m.coarse!==coarse){
        if(m){m.mesh.removeFromParent();m.mesh.dispose()}
        m=model(s,this.geometry,this.material,coarse)
        this.decks.set(s,m);this.group.add(m.mesh)
      }
      m.mesh.visible=true
      illuminate(m,mode)
    }
  }
  dispose(){
    this.group.removeFromParent()
    for(const model of this.decks.values())model.mesh.dispose()
    this.decks.clear()
    this.material.dispose()
    this.geometry.dispose()
  }
}
