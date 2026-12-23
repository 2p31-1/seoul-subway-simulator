import {platformDetails} from './platform-details.ts'
import {stationSurvey} from './station-survey.ts'
import {DataTexture,DoubleSide,LinearFilter,LinearMipmapLinearFilter,MeshStandardMaterial,PlaneGeometry,RepeatWrapping,Vector3} from 'three'
import type {Platform} from '../course.ts'
import {HALF,PI,tint,type Batch,type ProfilePoint,type Shade} from './geometry.ts'
import {supports,cheongdamSuspension} from './catenary.ts'
import type {signs} from './signs.ts'
import {stationFont} from './koreanSigns.ts'
import {canvasMap} from './materials.ts'
import {finishPitch} from './platform-finish.ts'
import {vergeLand} from './verge.ts'
import {jayangRampRows,ttukseomRoadLevel} from './ttukseom.ts'

type Labels=ReturnType<typeof signs>
const teal=0x408388,windowBlue=0x476673,silver=0xb8b9af,fascia=0x51a7be
const pillar=0x9cc8b0,foot=0x31bda7,handrail=0xbac3bf

// The name and neighbouring stations wrap round the column. Keep the
// lettering UVs uniform along the arc and the backing clear of the sleeve.
function plate(width:number,height:number,radius:number){
  const mesh=new PlaneGeometry(width,height,12,1),p=mesh.attributes.position
  for(let i=0;i<p.count;i++){
    const a=p.getX(i)/radius
    p.setXYZ(i,Math.sin(a)*radius,p.getY(i),Math.cos(a)*radius)
  }
  mesh.computeVertexNormals()
  return mesh
}
// One bay of a tubular truss seen from the side: two chords and a pair of
// braces. Clear between them.
function lattice(b:Batch){
  const key='Jayang roof truss'
  if(b.kit.has(key))return key
  const size=64,rgba=new Uint8Array(size*size*4).fill(255)
  for(let i=0;i<size;i++)for(let j=0;j<size;j++){
    const u=(j+.5)/size,v=(i+.5)/size
    const chord=Math.min(v,1-v)-.13,brace=Math.abs(Math.abs(2*u-1)-v)/Math.sqrt(5)*2-.1
    rgba[(i*size+j)*4+3]=255*Math.max(0,Math.min(1,.5-Math.min(chord,brace)*size/2))
  }
  const map=b.kit.keep(new DataTexture(rgba,size,size))
  map.wrapS=RepeatWrapping;map.magFilter=LinearFilter;map.minFilter=LinearMipmapLinearFilter
  map.generateMipmaps=true;map.anisotropy=4;map.needsUpdate=true
  return b.kit.set(key,new MeshStandardMaterial({map,alphaTest:.36,roughness:.7,side:DoubleSide}))
}
const namePlate=plate(.9,1.2,.701),backPlate=plate(.945,1.249,.691)

// Turquoise entrance totem with yellow cap from the February 2024
// photograph of exit 1. The park entrances use the same family here.
function entranceSign(b:Batch,n:number){
  const key='Jayang entrance '+n
  if(!b.kit.has(key)){
    const tex=canvasMap(128,704,(p,w,h)=>{
      p.fillStyle='#14697f';p.fillRect(0,0,w,h)
      p.fillStyle='#ffbe29';p.fillRect(0,0,w,120)
      p.textAlign='center';p.textBaseline='middle'
      const label=(s:string,y:number,size:number,color='#f4efe0')=>{
        p.fillStyle=color;p.font='700 '+size+'px '+stationFont(false,s)
        p.fillText(s,w/2,y,w-12)
      }
      label(String(n),46,82,'#182637')
      label('출입구',98,23,'#182637')
      p.fillStyle='#708015';p.beginPath();p.arc(64,186,39,0,PI*2);p.fill()
      label('728',188,36)
      for(const [i,s] of [...'자양역'].entries())label(s,304+107*i,76)
      label('Jayang',610,30)
      label('뚝섬한강공원',662,21)
    })
    b.kit.sign(key,tex,.85)
  }
  b.ownSign(key)
  return key
}

// OSM 946455007, 946455008/9. Along the line, positive t points toward
// Cheongdam Bridge. Across the line, positive u points toward exit 2.
// The two navigable axes diverge slightly, so anchor the platform to the
// active rails and the riverside link to its surveyed footprint instead.
export function jayangStation(b:Batch,st:Platform,labels:Labels,f:number,gap:number){
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const {dir}=b.course,h=st.half,edge=gap/2+st.edge
  const at=(t:number)=>st.d+dir*t,q=(u:number)=>gap/2+dir*u
  const point=(t:number,u:number,y:number)=>b.coord(at(t),q(u),y)
  const ground=(t:number,u:number)=>{
    const p=point(t,u,0)
    return (vergeLand.get(b.course)?.ground?.(p.x,p.z)??st.ground??14)-p.y
  }
  const box=(mat:string,t:number,u:number,y:number,w:number,height:number,l:number,color:number)=>
    b.box(mat,at(t),q(u),y,w,height,l,color)
  const post=(mat:string,t:number,u:number,lo:number,hi:number,r:number,color:number)=>
    b.pole(mat,at(t),q(u),(hi+lo)/2,r,hi-lo,color)
  const strip=(mat:string,t0:number,t1:number,profile:ProfilePoint[],color:Shade,tile=1,step=4)=>{
    const pts=profile.map(([x,y,v]):ProfilePoint=>[q(x),y,v])
    if(dir<0)pts.reverse()
    b.sweep(mat,Math.min(at(t0),at(t1)),Math.max(at(t0),at(t1)),pts,color,tile,step)
  }

  // The transverse beams carry two separate decks over Gangbyeonbuk-ro.
  // Leave the full width of the road clear between the north and south halls.
  const slab=(a:number,z:number,left:number,right:number,y:number,height:number)=>{
    strip('cement',a,z,[[left,y],[left,y-height],[right,y-height],[right,y]],0xa7a396,2.3)
    strip('cement',a,z,[[left,y],[right,y]],0x99978e,2.3)
  }
  slab(-h,h,-edge,edge,-.416,1.2)
  const stairOpenings=[[-65,-50],[48,63]]
  const hallFloor=22-b.frame(st.d).y
  for(const side of [-1,1]){
    const x=(r:number)=>side*r
    const limit=side===1?10.47:13.87
    const outside=side===1?10.83:13.96
    const back=limit-.09
    const column=x(7.35)
    const active=side*dir===st.side
    const stair=side===1?9.18:10.2
    const toe=stair-1.12,heel=stair+1.12
    const pave=(a:number,z:number,l:number,r:number)=>{
      const lo=side<0?-r:l,hi=side<0?-l:r
      slab(a,z,lo,hi,f-.155,f+1.385)
      strip('granite',a,z,[[lo,f-.16],[lo,f],[hi,f],[hi,f-.16]],tint(survey.floor??0xe8ecf5,4.25),1.89)
    }
    // A separate staircase at each end of each platform. The two pairs
    // descend into independent concourses, with no room above the wires.
    let t0=-h
    for(const [a,z] of stairOpenings){
      pave(t0,a,edge,outside)
      pave(a,z,edge,toe);pave(a,z,heel,outside)
      // The south west stair runs back over the exit 3 flight, landing
      // on the solid concourse north of the opening in its floor.
      const down=a<0||side<0?-1:1,start=down<0?z:a
      box('ribs',start-down*.34,x((edge+2.04+stair)/2),f+.015,stair-edge-2.04,.015,.31,0xe7bd61)
      const count=42,rise=(f-hallFloor)/count
      for(let i=0;i<count;i++){
        const t=start+down*((i+.5)*.31+Math.floor(i/14)*.99)
        const y=f-(i+1)*rise
        const extra=i%14===13&&i<count-1?.99:0
        box('base',t+down*extra/2,x(stair),y-.155,2.25,.31,.318+extra,0xbcb9b1)
      }
      for(const xx of [toe,heel]){
        box('glass',(a+z)/2,x(xx),f+.55,.052,1.04,z-a,0x8ac5b9)
        box('steel',(a+z)/2,x(xx),f+1.09,.073,.07,z-a,handrail)
        for(let i=0;i<=10;i++)box('steel',a+i*1.5,x(xx),f+.54,.052,1.08,.052,handrail)
        const rail=x(xx+(xx===toe?.075:-.075))
        for(let flight=0;flight<3;flight++){
          const a=start+down*flight*5.33,y=f+.9-flight*14*rise,z=a+down*4.34
          const low=point(z,rail,y-14*rise)
          const wall=(t:number,h:number)=>point(t,x(xx),h)
          b.quad('tile',wall(a,f),wall(z,f),wall(z,y-14*rise-1.4),wall(a,y-1.4),0xadc8c3)
          b.rod('steel',point(a,rail,y),low,.033,handrail)
          if(flight!==2){
            b.rod('steel',low,point(z+down*.99,rail,y-14*rise),.033,handrail)
            const height=f-y+14*rise+1.4
            box('tile',z+down*.495,x(xx),f-height/2,.074,height,.99,0xadc8c3)
          }
        }
      }
      const end=start+down*15
      box('steel',end,x(stair),f+1.09,2.31,.07,.073,handrail)
      box('glass',end,x(stair),f+.55,2.22,1.04,.052,0x83c0bc)
      t0=z
    }
    pave(t0,h,edge,outside)
    // The yellow tactile path turns to each stair head. Short red boarding
    // tiles mark the actual door positions rather than a regular metre grid.
    const tactile=(u:number,w:number,mat:string,color:Shade,y:number)=>{
      const centre=x(u)
      strip(mat,-h,h,[[centre-w/2,y],[centre+w/2,y]],color,.3)
    }
    tactile(edge+.62,.30,'bumps',tint(0xdceaff,1.27),f+.012)
    tactile(edge+2.04,.31,'ribs',tint(0xdceaff,1.24),f+.012)
    tactile(edge+.12,.22,'base',0x55585c,f+.008)
    const reflection=x(edge+1.36)
    strip('reflection',-h,h,[[reflection-.53,f+.024],[reflection+.53,f+.024]],0xe5fffa,1.06)
    const train=b.course.line.train
    for(let j=0;j<train.count;j++)for(const door of train.doors){
      const t=dir*(b.course.halfTrain-(j+.5)*train.length-door)
      const base=x(edge+.62)
      strip('bumps',t-.68,t+.68,[[base-.15,f+.018],[base+.15,f+.018]],tint(0x582bff,5),.3)
      const mark=(dt:number,lateral:number)=>point(t+dt,base+x(lateral),f+.023)
      b.quad('base',mark(-.107,.123),mark(.107,.123),mark(.009,-.079),mark(-.009,-.079),0x36363a)
    }
    for(const t of [-h,h]){
      const mid=x((edge+limit)/2)
      box('paint',t,mid,f+.51,limit-edge,.98,.136,0xb0d4ca)
      box('glass',t,mid,f+1.96,limit-edge,1.91,.026,0x78a6b8)
      for(const y of [f+.98,f+2.92])box('paint',t,mid,y,limit-edge,.091,.09,teal)
      for(let r=edge;r<limit+.12;r+=1.27)box('paint',t,x(r),f+1.97,.079,2.05,.12,teal)
    }

    // White ribbed barrel roof above a teal double-chord lattice, as in
    // the 2020 and February 2024 views of the Jangam platform.
    const girder=survey.beam??teal
    const roof=platformDetails(b.course.line.code,st.stop.code,-side)
    const rib=(i:number)=>[x(6.86+(limit-6.86)*Math.sin(i*HALF/6)),4.54+2.19*Math.cos(i*HALF/6)]
    const vault:ProfilePoint[]=[[x(3.55),6.73]]
    for(let i=0;i<=6;i++){
      const [u,y]=rib(i)
      vault.push([u,y])
      strip('paint',-h,h,[[u-.058,y-.09],[u-.058,y+.05],[u+.058,y+.05],[u+.058,y-.09]],girder)
    }
    strip('paint',-h,h,vault,roof.ceiling??survey.ceiling??0x729fa0)
    strip('base',-h,h,vault.map(([u,y])=>[u,y+.08]),0xd2d3cc)
    for(let t=-h;t<h;t+=2.9){
      const seam=(i:number,offset:number)=>point(t+offset,vault[i][0],vault[i][1]+.094)
      for(let i=1;i<vault.length;i++){
        b.quad('paint',seam(i-1,0),seam(i,0),seam(i,.054),seam(i-1,.054),0xa1acac)
      }
    }
    // Orange skylights alternate between two rows of the vault.
    for(let j=0;-h+2.5*(j+1)<=h;j++){
      const t=-h+2.5*j,i=3+j%2
      const [u,y]=vault[i],[v,z]=vault[i+1]
      b.quad('paint',point(t+.3,u,y-.03),point(t+2.2,u,y-.03),point(t+2.2,v,z-.03),point(t+.3,v,z-.03),0xffa566)
    }
    for(const u of [3.75,5.88])box('paint',0,x(u),6.44,.18,.46,2*h,girder)
    // Light trusses 2.5 m apart carry the vault. Chords and web are a
    // cut-out strip, so that the close spacing does not cost triangles.
    // The thin lower flange gives them a width from below.
    const web=lattice(b),frames=Math.round(2*h/2.5)
    for(let j=0;j<=frames;j++){
      const t=-h+2*h*j/frames
      const line=[[x(3.55),6.73,x(3.55),6.42],...Array.from({length:7},(_,i)=>{
        const [u,y]=rib(i)
        return [u,y,u-x(.31*i/6),y-.31]
      })] as [number,number,number,number][]
      for(let i=1;i<line.length;i++){
        const [u0,y0,v0,z0]=line[i-1],[u1,y1,v1,z1]=line[i]
        b.quad(web,point(t,v0,z0),point(t,v1,z1),point(t,u1,y1),point(t,u0,y0),girder,.31)
        b.quad('paint',point(t-.045,v0,z0),point(t-.045,v1,z1),point(t+.045,v1,z1),point(t+.045,v0,z0),girder)
      }
    }
    // Blue spandrel panels, transoms and the continuous clerestory.
    box('base',0,x(back),f+.51,.12,1.02,2*h,0xb4d2d3)
    strip('wall-square',-h,h,[[x(back-.066),f+.02],[x(back-.066),f+1.02]],0xc4e0e0,finishPitch['wall-square'],10)
    box('glass',0,x(back),3.21,.042,2.14,2*h,0x7eb0b5)
    for(const y of [2.13,3.68,4.32])box('paint',0,x(back),y,.188,.088,2*h,teal)
    box('paint',0,x(back),4.47,.18,.26,2*h,teal)
    for(let i=-85;i<=85;i+=2)box('paint',i,x(back),3.21,.166,2.23,.058,teal)
    // Longitudinal roof girder with paired braces at the end columns.
    box('paint',0,column,6.29,.23,.22,2*h,teal)
    for(let i=-8;i<=8;i++){
      const t=i*10,d=at(t)
      // Rounded column, darker lower sleeve and the pale stripe between.
      post('paint',t,column,f,5.91,.666,survey.postColor??pillar)
      post('base',t,column,f,f+.065,.683,0x293439)
      post('paint',t,column,f+.06,f+.93,.675,survey.base??foot)
      post('base',t,column,f+.93,f+1.044,.674,0xd6dbcb)
      post('base',t,column,5.76,6.21,.84,survey.postColor??pillar)
      box('base',t,x(5.32),6.11,5.01,.47,.51,0x979892)
      box('paint',t,x(6.31),5.16,.159,.155,8.76,0x354846)
      box('lamp',t,x(6.31),5.074,.125,.027,8.72,0xe3fff1)
      // Drop lights on the column collars, plus the short transverse
      // shades and conduits visible in the platform photographs.
      for(const k of [-1,1]){
        if(Math.abs(i)===8)b.rod('paint',point(t+k*.25,column,5.19),point(t+k*2.1,column,6.24),.081,teal,.15)
        box('base',t+k*.66,column,4.73,.24,.153,.432,0x56605d)
        box('lamp',t+k*.66,column,4.65,.187,.024,.34,0xffecd6)
      }
      box('paint',t,x(6.79),5.393,1.16,.115,.24,0x446966)
      box('base',t,x(6.31),5.259,.146,.39,.139,teal)
      if(i%2===0){
        const yaw=-side*dir*HALF
        const sign=active?labels.pole:labels.farPole??labels.pole
        b.place(backPlate,'rubber',d,q(column),f+1.55,1,1,1,0x292f2f,yaw)
        b.place(namePlate,sign,d,q(column),f+1.55,1,1,1,0xffffff,yaw)
        box('base',t,x(6.743),4.39,.27,.35,.18,0x435154)
        box('rubber',t,x(6.596),4.39,.04,.29,.126,0x1f292e)
      }
      if(Math.abs(i)>4&&Math.abs(i)<7)continue
      if(i===-3||i===3){
        box('base',t-2.5,x(back-.1),f+1.48,.123,1.62,2.62,0x405050)
        b.face(labels.map,at(t-2.5),q(x(back-.173)),f+1.48,2.54,.635,-side*dir*HALF)
        box('paint',t-2.5,x(back-.21),f+.457,.197,.914,.467,0xa63a30)
        box('base',t-2.5,x(back-.32),f+.607,.024,.148,.257,0xeae9dc)
      }
      if(i%3===0){
        for(const y of [f+.47,f+.78]){
          box('base',t+3,x(back-.415),y,y===f+.47?.506:.075,.142,2.68,0xb38057)
        }
        for(const k of [-1,1])box('steel',t+3+k*.97,x(back-.42),f+.201,.42,.41,.092,silver)
      }
      const exit=Math.abs(i)===4,led=i===-2||i===2
      if(!exit&&!led&&i%3!==0)continue
      const panel=exit?(t>0?labels.farExit??labels.exit:labels.exit):led?labels.led:active?labels.platform:labels.farPlatform??labels.platform
      const u=x(5.44),y=4.095,w=2.71,height=exit?.655:led?.745:.544
      box('base',t+1.7,u,y,w+.096,height+.077,.14,0x344343)
      for(const k of [-1,1]){
        box('steel',t+1.7,u+k*.99,(y+6.7)/2,.042,6.7-y,.042,silver)
        b.face(panel,at(t+1.7)+k*.073,q(u),y,w,height,k>0?PI:0)
      }
    }
  }
  // Continuous shadowed ceiling over both tracks, suspended catenary.
  box('base',0,0,6.949,8.37,.414,2*h,0x646862)
  rampGirders(b,st,gap)
  for(let t=-h;t<=h;t+=5){
    box('paint',t,0,6.59,7.51,.235,.23,0x48615f)
    if(t%10===0)box('base',t,0,6.197,6.36,.32,.56,0x959794)
  }
  supports(st.d-h,st.d+h,d=>{
    b.box('steel',d,gap/2,6.419,7.46,.19,.29,0x859695)
    for(const axis of [0,gap]){
      b.box('paint',d,axis,6.593,.143,.36,.149,0x768780)
      cheongdamSuspension(b,d,axis,axis===0?-1:1,6.407)
    }
  })

  // The two short blue-glazed buildings are below the tracks, not above
  // them. Their intermediate floor meets the gallery deck at about 22 m.
  // Building setbacks, mullions and landings are estimated from the April
  // 2024 east entrance and April 2026 plaza photographs.
  for(const north of [true,false]){
    const a=north?-h:24,z=north?-21:h
    const t=(a+z)/2,l=z-a,left=-14,right=north?14.73:10.87,mid=(left+right)/2
    const concourse=(start:number,end:number,lo:number,hi:number)=>{
      slab(start,end,lo,hi,hallFloor,.83)
      strip('base',start,end,[[lo,hallFloor+.012],[hi,hallFloor+.012]],0xc2c0b1)
    }
    if(north)concourse(a,z,left,right)
    else{
      // Exit 3 climbs beneath the west platform. Its flight passes
      // through this floor, between the outer wall and the pier row.
      concourse(a,55,left,right)
      concourse(55,76.4,left,-13.37)
      concourse(55,76.4,-9.03,right)
      concourse(76.4,z,left,right)
      for(const u of [-13.37,-9.03]){
        box('glass',65.7,u,hallFloor+.54,.06,1.08,21.4,0x82b4be)
        box('steel',65.7,u,hallFloor+1.09,.08,.08,21.4,handrail)
      }
    }
    for(const s of [-1,1]){
      const wall=s<0?left:right
      const face=q(wall+s*.226)
      const windowY=hallFloor+1.56
      // The final metres of the south hall already lie on the curve.
      // Follow the deck there, or the slab breaks through the facade.
      const skin=(mat:string,y:number,depth:number,height:number,color:number)=>{
        const lo=wall-s*depth*.5,hi=wall+s*depth*.5
        const top=y+height*.5,bottom=y-height*.5
        strip(mat,a,z,[[lo,bottom],[hi,bottom],[hi,top],[lo,top],[lo,bottom]],color,1,7)
      }
      skin('paint',windowY,.183,1.93,windowBlue)
      skin('paint',hallFloor-.159,.218,1.50,fascia)
      skin('paint',.02,.228,7.22,fascia)
      skin('base',3.961,.224,.65,windowBlue)
      // Recessed upper windows and the aluminium mullion courses.
      for(let j=0;j<l;j+=1.79){
        box('paint',a+j,wall+s*.119,3.961,.069,.652,.049,0x8fabb5)
      }
      for(const y of [hallFloor-.94,hallFloor+.632,hallFloor+2.48,-1.63,.48,3.64,4.29]){
        skin('steel',y,.34,.126,silver)
      }
      const n=Math.ceil(l/1.79)
      for(let j=0;j<n;j++){
        const m=a+j*l/n
        box('base',m,wall+s*.105,windowY,.049,1.84,.056,silver)
        box('base',m,wall+s*.102,.02,.027,7.1,.025,0x4e8999)
        if(j%3===0)box('paint',m,wall+s*.107,windowY+.73,.033,.189,1.626,0x96b5c9)
      }
      // The sign is mounted on the plaza-facing outer wall.
      const centre=north?-49:62.4
      b.face(labels.exterior,at(centre),face,-.576,23.7,4.74,s*dir*HALF)
      const outer=s<0?-13.78:10.52
      if(Math.abs(wall-outer)>.27){
        const overhang=(wall+outer)/2,width=Math.abs(wall-outer)
        box('paint',t,overhang,4.45,width+.33,.143,l,0xb8d3cf)
        box('base',t,overhang,hallFloor+3.43,width+.18,.46,l,silver)
        for(let j=0;j<l;j+=5)box('paint',a+j,overhang,4.194,width,.35,.28,0x94adae)
      }
    }
    for(const tt of [a,z]){
      box('paint',tt,mid,hallFloor+1.56,right-left,1.91,.177,windowBlue)
      box('paint',tt,mid,hallFloor-.158,right-left,1.50,.211,fascia)
      box('paint',tt,mid,(hallFloor+1.21)/2,right-left,-1.27-hallFloor-2.49,.168,fascia)
      for(let u=left;u<right;u+=1.86)box('steel',tt,u,hallFloor+1.6,.052,1.96,.21,silver)
      for(const y of [hallFloor-.93,hallFloor+.58,hallFloor+2.49,-1.45]){
        box('base',tt,mid,y,right-left,.13,.26,silver)
      }
    }
    // The park access road crosses under the south hall at t=38–42.
    for(const tt of north?[-79,-57,-35,-21]:[24,47,65,82]){
      const beamStart=tt===65?-9.03:left+.4
      box('cement',tt,(beamStart+right-.4)/2,hallFloor-1.27,right-beamStart-.4,1.12,2.01,0x929187)
      for(const u of [tt===65?-7.75:-9.24,7.92]){
        const y=ground(tt,u)
        post('column',tt,u,y-.72,hallFloor-1.47,.914,0xc0c0b8)
        post('cement',tt,u,hallFloor-2.2,hallFloor-1.58,1.045,0xbcb7ac)
        // Support the rail beams above the concourse between stair openings.
        if(Math.abs(tt)<48||Math.abs(tt)>65)post('column',tt,u,hallFloor,-1.3,.61,0xc1c4be)
      }
    }
  }
  // Exposed gap over the expressway, with beams bearing on the halls.
  for(const u of [-10.1,-6.27,-2.1,2.1,6.27,9.87]){
    box('base',1.5,u,-2.34,.47,1.68,45.3,0x6c746f)
    box('paint',1.5,u,-3.12,.88,.152,45.32,0x626e68)
  }

  // OSM entrance nodes 3401325743–46. Different gradients on the park
  // and street sides follow the sampled terrain beneath the first tread.
  function stairs(n:number,start:number,u:number,end:number,v:number,width:number){
    const elevation=ground(start,u)+.12
    const dx=v-u,dt=end-start,run=Math.hypot(dx,dt)
    const rise=hallFloor-elevation,count=Math.max(4,Math.ceil(rise/.175))
    const flights=n===1?2:4,clear=1.28,step=(run-(flights-1)*clear)/count
    const landing=n===1||n===2?4.4:0
    const atPoint=(l:number,q:number,y:number)=>point(start+(dt*l-dx*q)/run,u+(dx*l+dt*q)/run,y)
    const yaw=-Math.atan2(dx,dt)
    const block=(mat:string,l:number,lateral:number,y:number,w:number,h:number,len:number,color:number)=>{
      const t=start+(dt*l-dx*lateral)/run,u0=u+(dx*l+dt*lateral)/run
      b.box(mat,at(t),q(u0),y,w,h,len,color,yaw)
    }
    const flight=(i:number)=>Math.floor(i*flights/count)
    const offset=(i:number)=>step*i+Math.min(flights-1,flight(i))*clear
    const level=(i:number)=>elevation+rise*i/count
    for(let i=0;i<count;i++){
      const l=offset(i),len=offset(i+1)-l
      const centre=n===1?2.08:width
      block('base',l+len/2,0,level(i+1)-.238,centre,.478,len+.03,0x908f87)
      block('base',l+.035,0,level(i+1),centre,.025,.053,0xd0c9ba)
      if(n===1)for(const s of [-1,1]){
        block('base',run*(i+.5)/count,s*1.867,level(i+1)-.238,1.66,.478,run/count+.04,0x454847)
      }
    }
    const sides=[-1,1]
    const frame=(l:number,y:number,j:number)=>{
      const angle=j*PI/8
      return atPoint(l,Math.cos(angle)*width*.54,y+3.18+Math.sin(angle)*.91)
    }
    for(let k=0;k<flights;k++){
      const i=Math.ceil(k*count/flights),j=Math.ceil((k+1)*count/flights)
      const p=offset(i),d=offset(j),e=d-(k===flights-1?0:clear)
      for(const s of sides){
        const side=s*(width/2-.05)
        const start=atPoint(p,side,level(i)),finish=atPoint(e,side,level(j))
        for(const h of [-.19,.49]){
          const height=new Vector3(0,h,0)
          b.rod('paint',start.clone().add(height),finish.clone().add(height),.133,0xaac8d4,.185)
        }
        const y0=level(i),y1=level(j)
        b.quad('base',atPoint(p,side,y0-.46),atPoint(e,side,y1-.46),atPoint(e,side,y1+1.04),atPoint(p,side,y0+1.04),0xb2d4de)
        b.rod('steel',atPoint(p,side,y0+1.084),atPoint(e,side,y1+1.084),.051,handrail)
        if(e<d)block('paint',(d+e)/2,side,y1+.278,.143,1.52,d-e,0xa9cdd7)
        if(n===1){
          // The neighbourhood entrance has a central staircase flanked
          // by two escalators. The balustrades follow a continuous slope.
          const x=s*1.04
          if(k===0)for(const r of [x,s*2.49]){
            b.quad('glass',atPoint(0,r,elevation),atPoint(run,r,hallFloor),atPoint(run,r,hallFloor+.98),atPoint(0,r,elevation+.98),0x052425)
            b.rod('rubber',atPoint(0,r,elevation+1),atPoint(run,r,hallFloor+1),.076,0x172226)
          }
        }
      }
      if(e<d){
        const t=start+dt*e/run,x=u+dx*e/run
        post('column',t,x,ground(t,x)-.59,level(j)-.28,.51,0xb9b7b0)
      }
      if(n===3||n!==1&&k===0)continue
      // Blue curved hoods, independent of the passenger doors.
      for(let arc=0;arc<8;arc++){
        b.quad('paint',frame(p,level(i),arc),frame(e,level(j),arc),frame(e,level(j),arc+1),frame(p,level(i),arc+1),0x69a7b5)
        b.rod('base',frame(p,level(i),arc),frame(p,level(i),arc+1),.071,0xa1cccd)
        if(e<d)b.quad('paint',frame(e,level(j),arc),frame(d,level(j),arc),frame(d,level(j),arc+1),frame(e,level(j),arc+1),0x69a7b5)
      }
      for(const s of sides){
        const side=s*width*.509
        b.rod('paint',atPoint(p,side,level(i)+.89),atPoint(p,side,level(i)+3.27),.074,teal)
        b.rod('steel',atPoint(p,side,level(i)+3.17),atPoint(e,side,level(j)+3.17),.102,silver)
        if(e<d)block('steel',(e+d)/2,side,level(j)+3.17,.204,.204,d-e,silver)
      }
      b.rod('lamp',atPoint(p,0,level(i)+3.8),atPoint(e,0,level(j)+3.8),.055,0xfff9c7,.14)
    }
    block('cement',run,0,hallFloor-.354,width+.1,.693,.38,silver)
    if(!landing)return
    // A right-angle turn on a level landing joins the east-side stairs
    // to the entrances. The open side faces the curtain wall.
    const wall=n===1?14.73:10.87,outside=u+width/2+.15
    const t=end+Math.sign(dt)*landing/2
    box('cement',t,(wall+outside)/2,hallFloor-.319,outside-wall+.15,.638,landing+.09,0xb7b6aa)
    for(let arc=0;arc<8;arc++){
      b.quad('paint',frame(run,hallFloor,arc),frame(run+landing,hallFloor,arc),frame(run+landing,hallFloor,arc+1),frame(run,hallFloor,arc+1),0x69a7b5)
    }
    box('paint',t,(wall+u-width/2)/2,hallFloor+3.18,u-width/2-wall+.1,.15,landing,teal)
    box('glass',t,outside-.18,hallFloor+1.57,.06,3.12,landing,0x83bec8)
    block('glass',run+landing,0,hallFloor+1.57,width,3.12,.06,0x83bec8)
    for(const l of [run,run+landing/2,run+landing]){
      for(const s of sides)block('paint',l,s*width/2,hallFloor+1.61,.14,3.22,.14,teal)
      block('base',l,0,hallFloor+3.16,width,.144,.16,silver)
    }
    for(const h of [.22,1.1,3.14]){
      block('paint',run+landing,0,hallFloor+h,width,.094,.134,teal)
      box('paint',t,outside-.18,hallFloor+h,.134,.094,landing,teal)
    }
  }
  stairs(1,-52.3,17.95,-31.5,17.95,5.43)
  stairs(2,77.7,14.1,53.2,14.1,4.3)
  stairs(3,76.2,-11.2,55,-11.2,4.08)
  stairs(4,-18.6,-39.3,-23.5,-14.09,3.78)
  // Paved approaches tie the end of each staircase to the uneven park.
  // Exit 1 has brick paving and bicycle racks on the neighbourhood side.
  function forecourt(a:number,z:number,u:number,v:number,color:number){
    const corners=(t:number,x:number)=>point(t,x,ground(t,x)+.111)
    for(let t=a;t<z;t+=3){
      const end=Math.min(t+3,z)
      b.quad('granite',corners(t,u),corners(end,u),corners(end,v),corners(t,v),tint(color,2.15),1.49)
    }
  }
  forecourt(-69,-44,5,25,0xe1a88d)
  forecourt(68,90,-18,20,0xd4d2cd)
  forecourt(-21.9,-15.45,-44,-38,0xcbc9bd)
  for(const [t,u] of [[-53,13.27],[68,16.89]]){
    for(let j=0;j<8;j++){
      const x=t+j*.87,y=ground(x,u)+.12
      for(const s of [-1,1])box('steel',x,u+s*.416,y+.345,.052,.751,.055,handrail)
      box('steel',x,u,y+.702,.054,.054,.88,handrail)
    }
  }
  for(const [n,t,u] of [[1,-54,14.57],[2,78.1,16.86],[3,76.9,-13.75],[4,-21.46,-39.7]]){
    const y=ground(t,u),key=entranceSign(b,n)
    post('steel',t,u,y-.25,y+3,.145,handrail)
    box('base',t,u,y+3.99,.462,2.42,.462,0xb4c3ba)
    for(const s of [-1,1]){
      b.face(key,at(t)+s*.233,q(u),y+3.99,.429,2.36,s>0?PI:0)
      b.face(key,at(t),q(u)+s*.233,y+3.99,.429,2.36,s*HALF)
    }
  }
  // Landings reach both the curtain wall and the top tread. Metal
  // frames give the park level entrances a threshold behind the hoods.
  for(const [t,u] of [[51,10.87],[-29.3,14.73],[39.5,-14],[-23.5,-14]]){
    const side=Math.sign(u)
    box('rubber',t,u+side*.135,hallFloor+1.57,.083,3.26,4.29,0x394747)
    box('paint',t,u+side*.191,hallFloor+1.48,.052,2.94,4.06,0x253c43)
    for(const shift of [-1.99,-.65,.65,1.99])box('steel',t+shift,u+side*.237,hallFloor+1.47,.044,2.88,.057,handrail)
    box('lamp',t,u+side*.264,hallFloor+2.87,.047,.046,3.89,0xffffdb)
  }

  // A covered footbridge joins exit 3 to the north cap of the J-Bug.
  const p0=point(39.5,-13.75,hallFloor),p1=new Vector3(7797.6,22,3849.9)
  const l=new Vector3().subVectors(p1,p0).normalize(),normal=new Vector3(l.z,0,-l.x)
  const bridge=(t:number,w:number,y:number)=>p0.clone().lerp(p1,t).addScaledVector(normal,w).add(new Vector3(0,y,0))
  // Span between the building faces without a post in the driveway.
  for(let i=0;i<=5;i++)b.rod('steel',bridge(i/5,-1.72,-.79),bridge(i/5,1.72,-.79),.096,0x576c72,.47)
  for(const h of [-.54,.03]){
    b.quad('base',bridge(0,-2.16,h),bridge(1,-2.16,h),bridge(1,2.16,h),bridge(0,2.16,h),0xcdcfc3)
  }
  for(const side of [-1,1]){
    const u=side*2.16
    b.quad('base',bridge(0,u,-.54),bridge(1,u,-.54),bridge(1,u,.03),bridge(0,u,.03),0xc1c5ba)
    for(const dy of [-.54,-1.27]){
      b.quad('paint',bridge(0,u*.72,dy),bridge(1,u*.72,dy),bridge(1,u*.85,dy),bridge(0,u*.85,dy),0x51656c)
    }
    b.quad('paint',bridge(0,u*.79,-1.27),bridge(1,u*.79,-1.27),bridge(1,u*.79,-.54),bridge(0,u*.79,-.54),0x637c83)
    b.quad('glass',bridge(0,side*1.95,.03),bridge(1,side*1.95,.03),bridge(1,side*1.95,3.31),bridge(0,side*1.95,3.31),0x79bebe)
    for(const h of [.051,1.22,3.27])b.rod('paint',bridge(0,side*1.95,h),bridge(1,side*1.95,h),.081,teal)
    for(let i=0;i<=10;i++)b.rod('paint',bridge(i/10,side*1.95,.03),bridge(i/10,side*1.95,3.38),.054,teal)
  }
  b.quad('base',bridge(0,-2.15,3.31),bridge(1,-2.15,3.31),bridge(1,2.15,3.31),bridge(0,2.15,3.31),0xe1e0ca)
}

// Above the two platform canopies, the Neungdong-ro turnaround (OSM
// 1590343352, 202271436 and 202271437) carries regular scene traffic.
// Interpolate supports from the actual paved lane instead of duplicating
// its alignment and leaving a seam at the top of the climbing ramp.
function rampGirders(b:Batch,st:Platform,gap:number){
  const c=b.course,mid=b.coord(st.d,gap/2,0),{dx,dz}=c.frame(st.d)
  const yaw=b.frame(st.d).yaw
  const spans=[-80,-54,-24,6,36,64,82,114]
  const rows=jayangRampRows()
  const path=rows.map(row=>new Vector3(row[0],ttukseomRoadLevel(c,row,row[0],row[1])!,row[1]))
  const end=rows[rows.length-1]
  path.push(new Vector3(end[2],ttukseomRoadLevel(c,end,end[2],end[3])!,end[3]))
  const along=(p:Vector3)=>c.dir*((p.x-mid.x)*dx+(p.z-mid.z)*dz)
  const cross=(p:Vector3)=>c.dir*((p.x-mid.x)*dz-(p.z-mid.z)*dx)
  const section=(i:number)=>{
    const p=path[i],tangent=path[Math.min(i+1,path.length-1)].clone().sub(path[Math.max(0,i-1)])
    const n=new Vector3(tangent.z,0,-tangent.x).normalize()
    return (x:number,depth:number)=>p.clone().addScaledVector(n,x).setY(p.y-depth)
  }
  for(let i=1;i<path.length;i++){
    const a=section(i-1),z=section(i)
    for(const s of [-1,1]){
      b.quad('base',a(s*1.69,.668),z(s*1.69,.668),z(s*1.69,1.57),a(s*1.69,1.57),0x4c605b)
      b.quad('paint',a(s*1.73,1.50),z(s*1.73,1.50),z(s*1.73,1.62),a(s*1.73,1.62),0x82908d)
    }
    b.quad('base',a(-1.73,1.62),z(-1.73,1.62),z(1.73,1.62),a(1.73,1.62),0x596766)
    const r=path[i-1],p=path[i],t0=along(r),t1=along(p)
    // Jayang Station 20260416.jpg, east elevation. The maintenance
    // gallery follows the outside of the ramp, including the U turn.
    if(t1<85){
      b.quad('base',a(-1.69,1.55),z(-1.69,1.55),z(-3.39,1.55),a(-3.39,1.55),0x8b9390)
      b.quad('steel',a(-3.4,1.55),z(-3.4,1.55),z(-3.4,1.42),a(-3.4,1.42),0x848680)
      for(const depth of [.46,.8,1.15]){
        b.quad('paint',a(-3.35,depth),z(-3.35,depth),z(-3.35,depth+.05),a(-3.35,depth+.05),silver)
      }
      b.rod('paint',a(-3.35,1.52),a(-3.35,.44),.028,silver,.056)
      if(i%2===0)b.rod('steel',a(-3.39,1.51),a(-1.65,1.51),.078,silver,.14)
      if(i%12===0){
        b.rod('paint',a(-3.03,-.85),a(-3.03,-6.6),.073,0x858780,.14)
        b.rod('paint',a(-3.03,-6.6),a(-1.63,-6.92),.051,silver,.116)
        b.rod('paint',a(-1.65,-6.92),a(-.77,-6.92),.088,silver,.3)
        b.rod('lamp',a(-1.54,-6.83),a(-.88,-6.83),.023,0xffecd3,.224)
      }
      if(t1<t0&&i%8===0&&Math.abs(t0)<78){
        const upper=a(-3.43,.52),lower=upper.clone().setY(mid.y+6.78)
        const rung=(s:number,f:number)=>lower.clone().lerp(upper,f).add(new Vector3(dx*.32*s,0,dz*.32*s))
        for(const s of [-1,1])b.rod('paint',rung(s,0),rung(s,1),.034,silver,.068)
        for(let j=1;j<11;j++)b.rod('paint',rung(-1,j/11),rung(1,j/11),.029,silver,.051)
      }
    }
    for(const t of spans){
      if(Math.min(t0,t1)>t||Math.max(t0,t1)<=t)continue
      const cap=r.clone().lerp(p,(t-t0)/(t1-t0))
      const u=cross(cap),top=cap.y-1.49
      if(t===114){
        // Cantilever from the east side, clear of both electrified lines.
        const pier=b.coord(st.d+t*c.dir,gap/2+c.dir*7.6,0)
        const base=vergeLand.get(c)?.ground?.(pier.x,pier.z)??10
        b.pole('column',st.d+t*c.dir,gap/2+c.dir*7.6,(base+top)/2-pier.y-.65,.97,top-base-.3,0xabb0a9)
        b.box('cement',st.d+t*c.dir,gap/2+c.dir*(u+7.6)/2,top-pier.y-.57,7.6-u+3.64,1.19,2.12,0x8f948d)
      }else{
        const y=mid.y+6.44
        b.block('column',cap.x,(y+top)/2,cap.z,1.58,top-y,1.69,0xb3b5a9,yaw)
        b.block('cement',cap.x,y+.33,cap.z,2.12,.76,2.2,0x999d98,yaw)
        b.block('cement',cap.x,top-.52,cap.z,4.28,.76,2.12,0x9fa19b,yaw)
        b.block('rubber',cap.x,top-.076,cap.z,2.97,.236,1.27,0x363d3d,yaw)
      }
    }
  }
}
