import {HALF} from '../geometry.ts'
import {barrel,barrelHeight,crossBoard,nameBoard,post,rib,shell,skylight,stools,type Shed} from './arex-parts.ts'

// Geomam (A07). One barrel covers both islands and all four tracks. Its sides
// turn down past the outer tracks. Tree columns carry the ribs and a service
// beam with two strips of light. Dimensions are estimated from the photos.
const base=.15,rise=9.35,power=2.8,white=0xdfe0dc
export const geomamHeight=({gap}:Shed,x:number)=>barrelHeight(x-gap/2,gap/2+3.2,base,rise,power)
export function geomamRoof(s:Shed){
  const {b,st,labels,a,z,f,gap}=s,c=gap/2,r=gap/2+3.2
  const points=barrel(c,r,base,rise,power,22),mid:[number,number]=[c,1.5]
  const height=(x:number)=>geomamHeight(s,x)
  shell(b,a,z,points,i=>{
    const x=(points[i][0]+points[i+1][0])/2,y=(points[i][1]+points[i+1][1])/2
    if(Math.abs(x-c)<2.5)return {light:true,outer:0,inner:0}
    if(y>1.7&&y<4.9)return {glass:true,outer:0xc7d9dc,inner:0}
    return {outer:0xc3c7c9,inner:y<2?0xb5ada2:0xb3b4b0}
  },mid)
  for(let i=1;i<points.length;i++)if(Math.abs((points[i][0]+points[i-1][0])/2-c)<2.5)
    skylight(b,a,z,points[i-1],points[i],Math.round((z-a)/3.4))
  // Longitudinal rails across the side glazing, and purlins above it.
  for(let i=1;i<points.length-1;i++){
    const [x,y]=points[i],q=x+Math.sign(c-x)*.09
    b.sweep('paint',a,z,[[q-.035,y-.05],[q-.035,y-.13],[q+.035,y-.13],[q+.035,y-.05]],white)
  }
  for(const k of [-1,1]){
    const x=c+k*(r-.06)
    b.sweep('cement',a,z,[[x+k*.3,-1.3],[x+k*.3,.5],[x-k*.1,.5],[x-k*.1,-1.3]],0xb2b1aa,2)
  }
  const n=Math.round((z-a)/3.4),pitch=(z-a)/n
  for(let i=0;i<=n;i++){
    const d=a+i*pitch
    rib(b,d,points,mid,.16,.085,white)
    if(i%2)continue
    rib(b,d,points,mid,.62,.05,white,6,16)
    for(let j=6;j<16;j++){
      const at=(p:[number,number],drop:number)=>{
        const l=Math.hypot(mid[0]-p[0],mid[1]-p[1])
        return b.coord(d,p[0]+(mid[0]-p[0])*drop/l,p[1]+(mid[1]-p[1])*drop/l)
      }
      b.rod('paint',at(points[j],j%2?.62:.16),at(points[j+1],j%2?.16:.62),.034,white,.068)
    }
  }
  for(const end of [a,z])rib(b,end,points,mid,.05,.2,0xc9cccd)
  for(const {left,right} of s.aprons){
    const m=(left+right)/2,tray=f+3.72
    b.sweep('base',a,z,[[m-.3,tray+.3],[m-.24,tray],[m+.24,tray],[m+.3,tray+.3],[m-.3,tray+.3]],0xe6e6e2)
    for(const k of [-1,1])b.sweep('lamp',a,z,[[m+k*.42-.05,tray+.02],[m+k*.42+.05,tray+.02]],0xf2f5f3)
    const bays=Math.round((z-a)/8.6),step=(z-a)/bays
    for(let i=0;i<bays;i++){
      const d=a+(i+.5)*step,stair=Math.abs(d-st.d)<8.6
      for(const k of stair?[-1.42,1.42]:[0])post(b,d,m+k,f,tray+.05,.2,0xe4e4e0,0x8d9091,.1)
      if(stair)b.box('paint',d,m,tray+.12,3.3,.22,.24,white)
      // Branches spread from the head of the column to the ribs.
      for(const k of [-1,1]){
        const arc:[number,number][]=[0,.3,.6,.85,1].map(t=>[m+k*3.5*t*t,0])
        const top=height(m+k*3.5)-.2
        arc.forEach((p,j)=>p[1]=tray+.2+(top-tray-.2)*Math.sin([0,.3,.6,.85,1][j]*HALF))
        for(let j=1;j<arc.length;j++)b.rod('paint',b.coord(d,arc[j-1][0],arc[j-1][1]),b.coord(d,arc[j][0],arc[j][1]),.085,white)
      }
      if(stair)continue
      for(const o of [-1,1])b.face(labels.pole,d,m+o*.21,f+1.62,.34,.46,o*HALF)
      if(i%3===0)stools(b,d+step/2,m,f,5,0x855c45)
      if(i%3===1)nameBoard(b,labels,st,d+step/2,m,f+2.85,tray)
      if(i%3===2)for(const o of [-1,1])crossBoard(b,o===st.side?labels.platform:labels.led,d+1.5,m+o*1.9,f+2.85,2.1,.42,height(m+o*1.9)-.3)
    }
  }
}
