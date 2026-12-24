import {jamsilOuter,pickets} from './stations/line2-rails.ts'
import * as T from 'three'
import {hanLayout} from './han.ts'
import type {Course,HanCrossing} from '../course.ts'
import type {Batch} from './geometry.ts'
import {spans} from './bridges.ts'
import {cheongdamBridge} from './cheongdam.ts'
import {gapAt} from './way.ts'
import {jungangBridge} from './jungang.ts'
import {gyeongchunBridge} from './gyeongchun-spans.ts'
import {donghoPiers,donghoTruss} from './dongho-truss.ts'

type Roads=Record<string,number[][]>
type Anchor={x:number,z:number,y:number}
const roadEnds=new WeakMap<number[],Anchor>()
const deckTop=.645
// OSM node coordinates in seoul-streets.bin, north and south. Locate the
// shared end of the retained approach, not the nearest point on a curve.
// At Dongjak the eastern road continues north from a different OSM way.
const approaches:Record<string,number[][]>={
  K2:[[-1,10465,3700,10971,4692]],
  K3:[[1,3537,2842,4093,3834],[-1,3548,2808,4126,3856]],
  K4:[[1,455,5307,204,6713],[-1,480,5312,226,6710]]
}
function deckAnchor(c:Course,d:number,side:number,edge:number):Anchor{
  const p=c.frame(d)
  const offset=c.layoutSign(d)*edge/2+c.dir*side*(edge/2+2.93+(c.line.code==='K2'?2.4:5.9))
  return {x:p.x-p.dz*offset,z:p.z+p.dx*offset,y:p.y+deckTop}
}
export function metroDeckLevel(_c:Course,row:number[],x:number,z:number){
  const anchor=roadEnds.get(row)
  if(anchor&&anchor.x===x&&anchor.z===z)return anchor.y
}
// Only alter the current course's tile view. A shared road from a previous
// game or opposite direction must never inherit this alignment or level.
export function metroBridgeRoads(c:Course,roads:Roads){
  const lines=approaches[c.line.code]
  if(!lines)return roads
  const span=spans(c).find(s=>c.line.code!=='K2'||c.frame(s.mid).x>0)
  if(!span)return roads
  const {a,b,mid}=span,p=c.frame(mid),radius=(b-a)/2+100
  const result:Roads=Object.create(roads)
  const anchors=new Map<string,Anchor&{bank:number}>()
  const gap=gapAt(c,mid)
  for(const [side,x,z,u,v] of lines){
    anchors.set(x+','+z,{...deckAnchor(c,c.dir>0?a:b,side,gap),bank:-1})
    anchors.set(u+','+v,{...deckAnchor(c,c.dir>0?b:a,side,gap),bank:1})
  }
  for(let i=Math.floor((p.x-radius)/250);i<=Math.floor((p.x+radius)/250);i++){
    for(let j=Math.floor((p.z-radius)/250);j<=Math.floor((p.z+radius)/250);j++){
      const k=i+','+j,rows=roads[k]
      if(!rows)continue
      let changed=false
      const keep:number[][]=[]
      for(const row of rows){
        const [x,z,u,v,w,bridge]=row
        if(!bridge||w<5){keep.push(row);continue}
        const cx=(x+u)/2,cz=(z+v)/2
        let d=mid+(cx-p.x)*p.dx+(cz-p.z)*p.dz
        const f=c.frame(d)
        d+=(cx-f.x)*f.dx+(cz-f.z)*f.dz
        const q=c.frame(d)
        if(d>=a&&d<=b&&Math.hypot(q.x-cx,q.z-cz)<24&&
           Math.abs((u-x)*q.dx+(v-z)*q.dz)>.94*Math.hypot(u-x,v-z)){
          changed=true
          continue
        }
        const first=anchors.get(x+','+z),anchor=first??anchors.get(u+','+v)
        if(!anchor){keep.push(row);continue}
        // A short segment can have its midpoint just outside the span
        // (south-east end at Dongho) but its other end on the bridge.
        if((first?v-z:z-v)*anchor.bank<0){changed=true;continue}
        const updated=row.slice()
        updated[first?0:2]=anchor.x
        updated[first?1:3]=anchor.z
        roadEnds.set(updated,anchor)
        keep.push(updated)
        changed=true
      }
      if(changed)result[k]=keep
    }
  }
  if(c.line.code==='K2'){
    // The car-only road extractor omitted the west-side path. Follow OSM
    // 711528038 and 1492216377 to the two banks. Width below six metres
    // keeps it out of the road traffic generator.
    const approach=(d:number,points:number[][])=>{
      const anchor=deckAnchor(c,d,1,gap)
      let {x,z}=anchor
      for(const [u,v] of points){
        const k=Math.floor((x+u)/500)+','+Math.floor((z+v)/500)
        const row=[x,z,u,v,4.4,1,0,0,0]
        if(x===anchor.x)roadEnds.set(row,anchor)
        result[k]=[...(result[k]??[]),row]
        x=u;z=v
      }
    }
    approach(c.dir>0?a:b,[[10435,3668],[10416,3631],[10410,3621],[10402,3612]])
    approach(c.dir>0?b:a,[[10965,4716],[10973,4732],[10988,4763],[11003,4794],[11018,4825]])
  }
  return result
}

// Model dimensions are visual estimates. The bridge axes follow the active track.
export function seoulBridge(b:Batch,start:number,end:number){
  const c=b.course,code=c.line.code
  if(code==='Ke')return b.finish() // Yeongjong is streamed with the guideway.
  if(c.track.han)return hanBridge(b,c.track.han)
  if(code==='Kc'&&jungangBridge(b,start,end))return b.finish()
  if(gyeongchunBridge(b,start,end))return b.finish()
  if(code==='K7')return cheongdamBridge(b,start,end)
  const dongho=code==='K3'
  const dongjak=code==='K4'
  const jamsil=code==='K2'&&c.frame(start).x>0
  const roadway=dongho||dongjak||jamsil
  // The three long river-channel spans of Dongjak carry Langer
  // arches. The approaches are shorter plate girders.
  const modules=jamsil?27:Math.max(1,Math.round((end-start)/(dongjak?40:56)))
  const archStart=Math.round((modules-6)/2)*8
  const panel=(end-start)/modules/8
  const blue=dongjak?0x3589b2:dongho?0x6ea4b5:code==='K2'?0x426c91:0x819a9a
  const edge=gapAt(c,(start+end)/2),middle=edge/2
  const beam=(a:number,x:number,y:number,z:number,u:number,v:number,w:number,h:number,color:number)=>{
    b.rod('paint',b.coord(a,x,y),b.coord(z,u,v),h/2,color,w)
  }
  // A tangent box per panel opens a wedge at every outside corner of a
  // curve. Shared cross-sections keep the underside and parapets closed,
  // including the two end faces. Follow the grade along both carriageways.
  const member=(key:string,x:number,y:number,w:number,h:number,color:number)=>{
    const l=x-w/2,r=x+w/2,lo=y-h/2,hi=y+h/2
    // A narrow bevel prevents smooth vertex normals rounding the entire
    // slab into a tube, particularly at grazing angles from the riverbank.
    const bevel=Math.min(.018,h*.16,w*.16)
    b.sweep(key,start,end,[[l,lo+bevel],[l,hi-bevel],[l+bevel,hi],[r-bevel,hi],
      [r,hi-bevel],[r,lo+bevel],[r-bevel,lo],[l+bevel,lo],[l,lo+bevel]],color,2,panel/2)
    for(const d of [start,end])b.box(key,d,x,y,w,h,.042,color)
  }
  const width=jamsil?4.4:10
  const y=.66
  for(const side of [-1,1]){
    const x=middle+side*(middle+2.93)
    member('paint',x,-.7,.33,1.95,blue)
    member('steel',x,.32,.46,.1,0x727e7d)
    if(roadway){
      const centre=x+side*(jamsil?2.4:5.9)
      // The Sincheon-bound road on Jamsil Railway Bridge was converted
      // to a cycleway. Seoul Future Heritage, htNo=309.
      const cycle=jamsil&&side*c.layoutSign(start)*c.dir>0
      member('base',centre,y-.83,width,1.63,0x666664)
      if(cycle){
        member('cement',centre+side*width/2,y,.42,.16,0xc0bfb5)
        pickets(b,start,end,centre+side*width/2,jamsilOuter)
      }else member('cement',centre+side*width/2,y+.37,.42,.86,0xc0bfb5)
      if(dongho){
        member('paint',centre+side*width/2,y-.95,.26,1.43,blue)
        member('strip',centre+side*(width/2+.15),y-.63,.086,.33,0x497dff)
      }
      if(cycle){
        b.sweep('paint',start,end,[[centre-2.12,deckTop+.009],[centre+2.12,deckTop+.009]],0x956358,2,panel/2)
        member('paint',centre-side*.7,y+.005,.088,.014,0xe5daba)
      }
    }
  }
  const pier=(d:number,x:number,w:number,road=false,extension=false)=>{
    const height=Math.max(2,c.frame(d).y-2.2)
    if(extension)b.box('cement',d,x,-2.09,w+1.16,1.21,4.16,0x969080)
    else{
      b.box('cement',d,x,-2.09,w+1.2,1.22,3.24,0x969080)
      const northDistance=c.dir>0?d-start:end-d
      if(dongho&&northDistance>190&&northDistance<1030){
        b.box('column',d,x,-2.64-height/2,3.6,height,3.2,0x948f86)
        for(const sign of [-1,1]){
          const p=b.coord(d,x,-5.87),q=b.coord(d,x+sign*3.71,-2.7)
          b.rod('cement',p,q,1.42,0xa9a48f,2.9)
        }
      }else b.box('column',d,x,-2.64-height/2,w-.72,height,2.64,0x948f86)
      b.box('cement',d,x,-height+.8,w+.64,2.06,3.75,0x6e7167)
    }
    // Estimated steel bearing plates and elastomeric pads take up the
    // difference between the pier cap (-1.48 m) and deck soffit (-.985 m).
    if(road)for(const s of [-1,1]){
      const at=x+s*width*.29
      b.box('steel',d,at,-1.44,1.19,.12,1.42,0x596269)
      b.box('rubber',d,at,-1.23,.90,.32,1.16,0x272c2a)
      b.box('steel',d,at,-1.024,1.22,.14,1.44,0x545f67)
    }
    else if(code==='Kf'||code==='KfG')
      for(const axis of [0,edge])b.box('steel',d,axis,-1.405,1.12,.19,1.55,0x505e67)
  }
  if(dongho){
    // The active crossing starts 20 m south of the end of Oksu's deck.
    const at=(d:number)=>c.dir>0?start+d-20:end-(d-20)
    donghoTruss((a,x,y,z,u,v,w,h,color)=>{
      beam(at(a),middle+x,y,at(z),middle+u,v,w,h,color)
      if(x===u&&(y>8||v>8)){
        const cap=y>8&&v>8
        const outside=middle+x+Math.sign(x)*(w/2+.025)
        b.rod(cap?'strip':'dim',b.coord(at(a),outside,y),b.coord(at(z),outside,v),
          cap?.1:.071,0xffb349,.09)
        if(cap)b.box('lamp',at(a),outside,y,.17,.34,.43,0xffb651)
      }
    },false)
    // The northern cap cantilevers back to the abutment, without
    // putting a column in Ttukseom-ro beneath it.
    const extension=at(21.9)
    for(const p of [extension,...donghoPiers.map(at),c.dir>0?end:start]){
      if(p<start||p>end)continue
      pier(p,middle,edge+5.8,false,p===extension)
      for(const side of [-1,1])pier(p,middle+side*(middle+2.93+5.9),width-1,true,p===extension)
    }
  }
  for(let i=0;i<modules*8;i++){
    const a=start+panel*i,z=a+panel,d=(a+z)/2
    const arch=dongjak&&i>=archStart&&i<archStart+48
    const footing=!dongho&&(arch?(i-archStart)%16===0:i%8===0)
    if(footing)pier(a,middle,edge+5.8)
    for(const side of [-1,1]){
      const x=middle+side*(middle+2.93)
      for(let n=-1;n<=1;n++)b.box('paint',d+panel*n/3,x,-.68,.53,1.9,.093,0x5b7170)
      if(arch){
        const n=(i-archStart)%16
        const height=(t:number)=>.41+10.65*t*(16-t)/64
        beam(a,x,height(n),z,x,height(n+1),.74,.9,blue)
        beam(a,x,height(n)+.44,z,x,height(n+1)+.44,.84,.07,0x6badca)
        if(n){
          b.box('paint',a,x,height(n)/2,.18,height(n),.21,blue)
          b.box('paint',a,x,.72,.45,.64,.39,0x386c8a)
        }
        if(n>=4&&n<=12){
          beam(a,x,height(n),a,middle,height(n),.38,.4,blue)
          if(n<12)beam(a,x,height(n),z,2*middle-x,height(n+1),.19,.18,0x4b92b4)
        }
      }
      if(roadway){
        const centre=x+side*(jamsil?2.4:5.9)
        if(!jamsil)for(const s of [-1,1])b.box('base',d,centre+s*width*.167,y+.02,.16,.035,panel*.48,0xe3dfcc)
        if(footing)pier(a,centre,width-1,true)
        const choice=(i*37+side*13+51)%29
        const cycle=jamsil&&side*c.layoutSign(a)*c.dir>0
        if(cycle){
          b.box('paint',d,centre+side*.74,y+.005,.09,.014,panel*.51,0xe5daba)
        }else if(choice<7){
          const lane=centre+(jamsil?0:((i%3)-1)*width*.304)
          const paint=[0xe5e4de,0xbcc0bf,0x232626,0x323b48,0xe2dfda,0x61757c,0xe18632][choice]
          const dir=c.layoutSign(a)*side
          b.box('rubber',d,lane,y+.26,1.78,.28,4.08,0x2e2a27)
          b.box('paint',d,lane,y+.64,1.83,.74,4.48,paint)
          b.box('steel',d-.19*dir,lane,y+1.19,1.69,.54,2.69,0x253440)
          b.box('paint',d-.19*dir,lane,y+1.49,1.57,.083,2.23,paint)
          b.box('rubber',d+dir*2.253,lane,y+.53,.82,.19,.042,0x26262a)
          b.box('base',d-dir*2.253,lane,y+.53,.44,.15,.044,0xd7d3c8)
          for(const shift of [-1.46,-.29,1.08])b.box('paint',d+dir*shift,lane,y+1.21,1.7,.5,.088,paint)
          for(const k of [-1,1]){
            b.box('paint',d+dir*2.25,lane+k*.63,y+.68,.4,.17,.084,0xeeeece)
            b.box('paint',d-dir*2.25,lane+k*.63,y+.74,.43,.18,.087,0x9b2c27)
            for(const end of [-1,1])b.rod('rubber',b.coord(d+end*1.46,lane+k*.75,y+.34),b.coord(d+end*1.46,lane+k*.96,y+.34),.333,0x272928)
          }
        }
        if(i%4===0){
          const pole=centre+side*(width*.5-.15)
          b.pole('steel',a,pole,y+4,.094,8,0x959b9c)
          beam(a,pole,y+8,a,pole-side*2.46,y+8.6,.12,.12,0x777d80)
          b.box('paint',a,pole-side*2.48,y+8.6,1.05,.2,.4,0x96999c)
        }
      }
    }
  }
  // A loop over panel starts never visits the far abutment.
  if(!dongho)pier(end,middle,edge+5.8)
  if(roadway&&!dongho)for(const side of [-1,1])
    pier(end,middle+side*(middle+2.93+(jamsil?2.4:5.9)),width-1,true)
  return b.finish()
}

// The six tracks themselves, including aerial contact wires, run across
// both abutments in way.ts. Only the bridge superstructure is batched here.
const steelSection=new T.BoxGeometry()
// Batch groups instances by geometry and material. Separate the small
// fittings into eight ~140 m sections so the camera needs only nearby ones.
const fittings=Array.from({length:8},()=>new T.BoxGeometry())
function hanBridge(b:Batch,h:HanCrossing){
  const c=b.course
  // Close the cut end of the shared earthwork behind the individual
  // abutments, including the wide gaps between decks at Noryangjin.
  for(const a of [h.north,h.south]){
    const p=hanLayout(c,a)!.positions
    const land=a+(a===h.north?-1:1)*c.dir
    b.box('cement',land,(p[0]+p[5])/2,-7.25,Math.abs(p[5]-p[0])+7.8,13.5,2.06,0x958f82)
  }
  // AKS E0060958: ten southern truss spans, seven Warren panels on A.
  // B uses the same single-track model. C and D use double diagonals.
  // The northern girder spacing and member dimensions are estimates.
  for(const [i,j] of [[0,0],[1,1],[2,3],[4,5]]){
    const local=i===2,single=i===j
    const panels=single?7:8,count=80+10*panels
    const nodes=Array.from({length:count+1},(_,k)=>{
      const t=k<=80?k*.45/80:.45+(k-80)*.55/(10*panels)
      const d=k===count?h.south:h.north+(h.south-h.north)*t
      const {positions:p,pair}=hanLayout(c,d)!
      return {d,p,pair,trim:fittings[Math.min(7,Math.floor(t*8))]}
    })
    const paint=local?0xb2b9ba:0x4fab80,dark=local?0x616a6e:0x275e49
    const half=single?2.83:5.16
    const height=single?7.22:8.04
    const centre=(p:number[])=>(p[i]+p[j])/2
    for(let k=0;k<=count;k++){
      const {d:a,p,pair,trim}=nodes[k],x=centre(p)
      const detail=(d:number,at:number,y:number,w:number,h:number,l:number,color:number)=>
        b.place(trim,'paint',d,at,y,w,h,l,color)
      const truss=k>=80,terminal=k===0||k===count
      const joined=single&&Math.abs(p[0]-p[1])<6.4
      const mid=joined?(p[0]+p[1])/2:x
      const width=2*half+(joined?Math.abs(p[0]-p[1]):0)
      const pier=truss?(k-80)%panels===0:k%4===0
      // A/B share a cap before the two tracks spread far enough apart.
      // The wider, stained plinth emerges about a metre above the river.
      if(pier&&!(joined&&i===1)){
        const water=5.7-b.frame(a).y,base=water+.94
        b.box('cement',a,mid,-2.39,width+.71,1.08,3.1,0xb3ada3)
        b.box('column',a,mid,(base-2.86)/2,width-.26,-2.86-base,2.52,0x978e81)
        b.box('cement',a,mid,water-.34,width+.7,2.74,3.58,0x65605a)
        b.box('cement',a,mid,water-.08,width+.78,.78,3.66,0x454640)
        if(terminal)b.box('cement',a,mid,-1.14,width+.85,1.62,3,0x9b968e)
      }
      // Both faces of the final span need a floor beam and end portal.
      if(!joined||i===0)b.box('paint',a,mid,-1.13,width,.98,.44,paint)
      if(truss)b.box('paint',a,x,height,half*2,.39,.38,paint)
      if(truss&&pier&&!single){
        // Deep transverse portal at the ends of the double-track spans.
        b.box('paint',a,x,height-.24,half*2,1.33,.54,paint)
        b.box('paint',a,x,height-.89,half*2,.1,.78,dark)
        for(let r=-4;r<=4;r++)detail(a,x+r*1.04,height-.24,.082,1.27,.64,dark)
      }
      if(pier)for(const side of [-1,1]){
        const edge=x+side*half
        b.box('steel',a,edge-side*(joined?1.72:.35),-1.73,.83,.34,1.08,dark)
        if(truss&&(single||terminal))b.box('paint',a,edge,height/2,.4,height,.42,paint)
      }
      if(k===count)break
      const {d:z,p:q}=nodes[k+1],u=centre(q)
      const beam=(xx:number,y:number,uu:number,v:number,w:number,height:number,col:number,section=steelSection)=>{
        // Keep the wide flange horizontal even when the bridge runs
        // obliquely to the world axes.
        const start=b.coord(a,xx,y),end=b.coord(z,uu,v)
        const axis=end.clone().sub(start),length=axis.length()
        axis.normalize()
        const across=new T.Vector3(axis.z,0,-axis.x).normalize()
        const m=new T.Matrix4().makeBasis(across,new T.Vector3().crossVectors(axis,across),axis)
        m.scale(new T.Vector3(w,height,length+.032)).setPosition(start.lerp(end,.5))
        b.add(section,'paint',m,col)
      }
      // Longitudinal plate girders and floor beams support all six tracks.
      for(const track of single?[i]:[i,j]){
        for(const side of [-1,1]){
          const offset=side*.78
          beam(p[track]+offset,-.87,q[track]+offset,-.87,.49,1.23,dark)
        }
      }
      // The two express decks share an edge where A and B converge.
      const shared=(s:number)=>joined&&s*c.dir===(i===0?1:-1)
      if(local){
        beam(x,-.46,u,-.46,9.23,.34,0x50443b)
        beam(x,-.15,u,-.15,.76,.23,0x847c70)
      }
      for(const s of [-1,1]){
        if(shared(s))continue
        const left=x+s*half,right=u+s*half
        beam(left,-.64,right,-.64,.31,1.96,dark)
        beam(left,.35,right,.35,.54,.092,paint,trim)
        beam(left-s*.63,-.13,right-s*.63,-.13,1.03,.16,local?0xb4b5b1:paint)
        for(const level of [.52,.92])beam(left,level,right,level,.064,.06,paint,trim)
        for(let l=0;l<3;l++){
          const d=a+(z-a)*l/3,at=left+(right-left)*l/3
          detail(d,at,.47,.058,.91,.058,paint)
          detail(d,at,-.63,.47,1.87,.067,paint)
        }
        if(!truss)continue
        beam(left,height,right,height,.5,.48,paint)
        beam(left,height+.25,right,height+.25,.68,.06,dark,trim)
        if(single){
          const apex=b.coord((a+z)/2,(left+right)/2,height)
          b.rod('paint',b.coord(a,left,.24),apex,.2,paint,.38)
          b.rod('paint',apex,b.coord(z,right,.24),.2,paint,.38)
        }else{
          beam(left,.24,right,height,.38,.41,paint)
          beam(left,height,right,.24,.24,.26,paint)
          b.box('paint',a,left,height*.5,.37,height,.35,paint)
          b.rod('paint',b.coord(a,left,height-1.6),b.coord(a,left-s*1.64,height),.115,paint,.26)
        }
        beam(left,height,u-s*half,height,.13,.16,dark)
        for(const level of [.35,height]){
          detail(a,left,level,.59,.95,.93,dark)
          detail(a,left-s*.31,level,.075,.87,1.1,paint)
          if(i===pair+(single&&c.dir===-1?1:0))for(let r=-2;r<=2;r++)
            detail(a+r*.207,left-s*.36,level-.3,.055,.071,.071,0x717370)
        }
      }
    }
  }
  b.finish()
  for(const mesh of [...b.group.children]){
    if(!(mesh instanceof T.InstancedMesh)||!fittings.includes(mesh.geometry))continue
    // Keep world-space instance matrices and Batch ownership for disposal.
    const lod=new T.LOD()
    lod.position.copy(mesh.boundingSphere!.center)
    mesh.position.copy(lod.position).negate()
    lod.addLevel(mesh,0)
    lod.addLevel(new T.Group(),220,.08)
    b.group.add(lod)
  }
  return b
}
