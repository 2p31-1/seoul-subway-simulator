import * as T from 'three'
import {hanLayout} from './han.ts'
import type {HanCrossing} from '../course.ts'
import type {Batch} from './geometry.ts'
import {gapAt} from './way.ts'

// Model dimensions are visual estimates. The bridge axes follow the active track.
export function seoulBridge(b:Batch,start:number,end:number){
  const c=b.course,code=c.line.code
  if(c.track.han)return hanBridge(b,c.track.han)
  const dongjak=code==='K4',upper=code==='K7'
  const jamsil=code==='K2'&&c.frame(start).x>0
  if(upper){
    // Wing walls enclose the last few bays where the lower deck
    // disappears into the Cheongdam portal, in either travel direction.
    const portal=c.dir===1?end:start
    for(const s of [-1,1]){
      const shift=(d:number)=>gapAt(c,d)*.5+s*(4.91+Math.abs(d-portal)*.028)
      const tip=portal-84*c.dir
      b.sweep('cement',Math.min(tip,portal),Math.max(tip,portal),
        [[-.18,-1.44],[-.18,6.82],[.18,6.82],[.18,-1.44]],0x858480,3.25,1.5,shift)
      for(let i=0;i<14;i++){
        const d=portal-(i+.5)*6*c.dir
        b.box('steel',d,shift(d),3.21,.5,7.18,.12,0x646560)
      }
    }
  }
  const roadway=code==='K3'||dongjak||jamsil||upper
  // The three long river-channel spans of Dongjak carry Langer
  // arches. The approaches are shorter plate girders.
  const modules=jamsil?27:Math.max(1,Math.round((end-start)/(dongjak?40:upper?43:56)))
  const archStart=Math.round((modules-6)/2)*8
  const panel=(end-start)/modules/8
  const blue=dongjak?0x3589b2:code==='K2'?0x426c91:0x819a9a
  const edge=gapAt(c,(start+end)/2),middle=edge/2
  const beam=(a:number,x:number,y:number,z:number,u:number,v:number,w:number,h:number,color:number)=>{
    b.rod('paint',b.coord(a,x,y),b.coord(z,u,v),h/2,color,w)
  }
  for(let i=0;i<modules*8;i++){
    const a=start+panel*i,z=a+panel,d=(a+z)/2
    const pier=(x:number,w:number)=>{
      const height=Math.max(2,c.frame(a).y-2.2)
      b.box('cement',a,x,-2.09,w+1.2,1.22,3.24,0x969080)
      b.box('column',a,x,-2.64-height/2,w-.72,height,2.64,0x948f86)
      b.box('cement',a,x,-height+.8,w+.64,2.06,3.75,0x6e7167)
    }
    const arch=dongjak&&i>=archStart&&i<archStart+48
    const footing=arch?(i-archStart)%16===0:i%8===0
    if(footing)pier(middle,edge+5.8)
    for(const side of [-1,1]){
      const x=middle+side*(middle+2.93)
      b.box('paint',d,x,-.7,.33,1.95,panel+.12,blue)
      b.box('steel',d,x,.32,.46,.1,panel+.1,0x727e7d)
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
      if(upper){
        // Paired V legs and transverse diaphragms carry the road deck
        // above the railway. The contact rail hangs from the soffit.
        if(i%8===0){
          const foot=x+side*.35
          b.box('column',a,foot,.32,1.44,2.18,2.13,0x878682)
          for(const sign of [-1,1]){
            const toe=a+sign*panel*.86
            if(toe<start||toe>end)continue
            beam(a,foot,.42,toe,foot,6.69,1.08,1.16,0x878e89)
            b.box('cement',toe,foot,6.4,1.57,.94,1.82,0x9e9d94)
          }
        }
        for(const at of [x,x+side*4.14,middle+side*2.64]){
          b.box('paint',d,at,6.54,.47,.87,panel+.15,0x576965)
          b.box('paint',d,at,6.11,.93,.1,panel+.15,0x6d7d73)
        }
        if(side===1)b.box('paint',a,middle,6.29,25.3,.65,.37,0x536562)
        b.box('paint',a,x,5.98,.62,.24,.89,0x637973)
      }
      if(roadway){
        const centre=upper?middle+side*6.5:x+side*(jamsil?2.4:5.9)
        const width=upper?13:jamsil?4.4:10
        const y=upper?8.5:.66
        b.box('base',d,centre,y-.83,width,1.63,panel+.18,0x666664)
        b.box('cement',d,centre+side*width/2,y+.37,.42,.86,panel+.12,0xc0bfb5)
        if(!jamsil)for(const s of [-1,1])b.box('base',d,centre+s*width*.167,y+.02,.16,.035,panel*.48,0xe3dfcc)
        if(footing&&!upper)pier(centre,width-1)
        const choice=(i*37+side*13+51)%29
        if(!upper&&choice<7){
          const lane=centre+(jamsil?0:((i%3)-1)*width*.304)
          const paint=[0xe5e4de,0xbcc0bf,0x232626,0x323b48,0xe2dfda,0x61757c,0xe18632][choice]
          const dir=c.dir*c.layoutSign(a)*side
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
  return b.finish()
}

// The six tracks themselves, including aerial contact wires, run across
// both abutments in way.ts. Only the bridge superstructure is batched here.
const steelSection=new T.BoxGeometry()
function hanBridge(b:Batch,h:HanCrossing){
  const c=b.course
  // 20 shorter plate girders in the north and 10 southern truss spans.
  const count=20*4+10*8
  const nodes=Array.from({length:count+1},(_,j)=>{
    const t=j<=80?j*.45/80:.45+(j-80)*.55/80
    const d=h.north+(h.south-h.north)*t
    return {d,p:hanLayout(c,d)!.positions}
  })
  for(const [i,j] of [[0,0],[1,1],[2,3],[4,5]]){
    const local=i===2,single=i===j
    const paint=local?0xb2b9ba:0x4fab80,dark=local?0x616a6e:0x275e49
    const half=single?2.83:5.16
    const centre=(p:number[])=>(p[i]+p[j])/2
    for(let k=0;k<=count;k++){
      const {d:a,p}=nodes[k],x=centre(p)
      const truss=k>=80,terminal=k===0||k===count
      if(k%(truss?8:4)===0){
        const depth=Math.max(3,c.frame(a).y-1)
        const width=2*half
        b.box('cement',a,x,-2.21,width+.81,1.13,3.1,0xb3ada3)
        b.box('column',a,x,-2.61-depth/2,width-.26,depth,2.52,0x978e81)
        b.box('cement',a,x,-depth+.48,width+.56,2.74,3.58,0x6b6a64)
        if(terminal)b.box('cement',a,x,-1.04,width+.85,1.4,3,0x9b968e)
      }
      if(k===count)break
      const {d:z,p:q}=nodes[k+1],u=centre(q)
      const beam=(xx:number,y:number,uu:number,v:number,w:number,height:number,col:number)=>{
        // Keep the wide flange horizontal even when the bridge runs
        // obliquely to the world axes.
        const start=b.coord(a,xx,y),end=b.coord(z,uu,v)
        const axis=end.clone().sub(start),length=axis.length()
        axis.normalize()
        const across=new T.Vector3(axis.z,0,-axis.x).normalize()
        const m=new T.Matrix4().makeBasis(across,new T.Vector3().crossVectors(axis,across),axis)
        m.scale(new T.Vector3(w,height,length+.032)).setPosition(start.lerp(end,.5))
        b.add(steelSection,'paint',m,col)
      }
      // Longitudinal plate girders and floor beams support all six tracks.
      for(const track of single?[i]:[i,j]){
        for(const side of [-1,1]){
          const offset=side*.78
          beam(p[track]+offset,-.9,q[track]+offset,-.9,.49,1.23,dark)
        }
      }
      // The two express decks share an edge where A and B converge.
      const shared=(s:number)=>single&&s*c.dir===(i===0?1:-1)&&Math.abs(p[0]-p[1])<2*half+.72
      if(local){
        beam(x,-.46,u,-.46,9.23,.34,0x50443b)
        beam(x,-.15,u,-.15,.76,.23,0x847c70)
      }
      b.box('paint',a,x,-1.13,half*2,.98,.44,paint)
      const height=single?7.22:8.04
      for(const s of [-1,1]){
        if(shared(s))continue
        const left=x+s*half,right=u+s*half
        beam(left,-.64,right,-.64,.31,1.96,dark)
        beam(left,.35,right,.35,.54,.092,paint)
        beam(left-s*.63,-.13,right-s*.63,-.13,1.03,.16,local?0xb4b5b1:paint)
        for(const level of [.52,.92])beam(left,level,right,level,.064,.06,paint)
        for(let l=0;l<3;l++){
          const d=a+(z-a)*l/3,at=left+(right-left)*l/3
          b.box('paint',d,at,.47,.058,.91,.058,paint)
          b.box('paint',d,at,-.63,.47,1.87,.067,paint)
        }
        if(!truss)continue
        beam(left,height,right,height,.5,.48,paint)
        beam(left,height+.25,right,height+.25,.68,.06,dark)
        const y=k%2?.24:height,v=k%2?height:.24
        beam(left,y,right,v,.38,.41,paint)
        if(!single){
          beam(left,v,right,y,.24,.26,paint)
          b.box('paint',a,left,height*.5,.37,height,.35,paint)
          b.rod('paint',b.coord(a,left,height-1.6),b.coord(a,left-s*1.64,height),.115,paint,.26)
        }
        beam(left,height,u-s*half,height,.13,.16,dark)
        for(const level of [.35,height]){
          b.box('paint',a,left,level,.59,.95,.93,dark)
          b.box('paint',a,left-s*.31,level,.075,.87,1.1,paint)
          if(i===hanLayout(c,a)!.pair)for(let r=-2;r<=2;r++)
            b.box('steel',a+r*.207,left-s*.36,level-.3,.055,.071,.071,0x717370)
        }
      }
      if(truss)b.box('paint',a,x,height,half*2,.39,.38,paint)
      if(k%4===0){
        if(!truss){
          for(const s of [-1,1])if(!shared(s))b.box('steel',a,x+s*half,3.29,.18,6.6,.18,0x59615c)
          b.box('steel',a,x,6.5,half*2,.24,.21,0x697271)
        }
        const top=truss?height:6.5
        for(const t of single?[i]:[i,j]){
          b.box('steel',a,p[t],(top+4.76)*.5,.044,top-4.76,.045,dark)
          b.pole('rubber',a,p[t],6,.107,.41,0x524536)
          b.box('steel',a,p[t],4.76,1.21,.046,.047,dark)
        }
      }
    }
  }
  return b.finish()
}
