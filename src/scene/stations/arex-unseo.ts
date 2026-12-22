import {HALF} from '../geometry.ts'
import {barrel,barrelHeight,crossBoard,rib,shell,stools,type Shed} from './arex-parts.ts'

// Unseo (A08). Curved tubular columns stand against the outer glazing and
// leave the side platforms clear. A swelling white soffit rises from the
// screen doors to a strip of skylight. Dimensions follow the 2026 photo.
const base=-.4,rise=8.75,power=2.35,white=0xe5e5e1
const radius=({aprons,gap}:Shed)=>Math.max(...aprons.map(p=>p.right))-gap/2+.42
export const unseoHeight=(s:Shed,x:number)=>barrelHeight(x-s.gap/2,radius(s),base,rise,power)
export function unseoRoof(s:Shed){
  const {b,st,labels,a,z,f,gap}=s,c=gap/2,r=radius(s)
  const points=barrel(c,r,base,rise,power,20),mid:[number,number]=[c,2.4]
  const height=(x:number)=>unseoHeight(s,x)
  const inner=gap/2+st.edge
  shell(b,a,z,points,i=>{
    const u=Math.abs((points[i][0]+points[i+1][0])/2-c),y=(points[i][1]+points[i+1][1])/2
    if(y<f-.2)return
    if(y>f+.5&&y<f+3.7)return {glass:true,outer:0x7fb0b2,inner:0}
    if(u>inner+.6&&u<inner+2.4)return {glass:true,outer:0xdfeaf0,inner:0}
    return {outer:0xc6cacc,inner:0xe6e6e2}
  },mid,1.95)
  for(let i=1;i<points.length-1;i++){
    const [x,y]=points[i]
    if(y<f)continue
    const q=x+Math.sign(c-x)*.08
    b.sweep('paint',a,z,[[q-.03,y-.04],[q-.03,y-.12],[q+.03,y-.12],[q+.03,y-.04]],white)
  }
  // Closely spaced window bars between the panel joints of the side walls.
  for(let i=1;i<points.length;i++){
    const [x,y]=points[i-1],[u,v]=points[i]
    for(const e of [.33,.67]){
      const h=y+(v-y)*e,q=x+(u-x)*e,k=Math.sign(c-q)
      if(h>f+.6&&h<f+3.7)b.sweep('paint',a,z,[[q+k*.03,h+.035],[q+k*.1,h+.035],[q+k*.1,h-.035],[q+k*.03,h-.035]],white,1,6)
    }
  }
  const n=Math.round((z-a)/3.15),pitch=(z-a)/n
  for(let i=0;i<=n;i++)rib(b,a+i*pitch,points,mid,.15,i%2?.055:.15,i%2?0xd1d2cf:white)
  for(const {left,right,fence} of s.aprons){
    // Outward from the tracks.
    const k=fence,edge=k<0?right:left,wall=k<0?left:right,m=(left+right)/2
    const head=f+2.95,low=f+.52
    b.sweep('base',a,z,[[wall,-1.3],[wall,low],[wall-k*.14,low],[wall-k*.14,f]],0xc9cac6)
    for(const y of [.62,1.02])b.sweep('steel',a,z,[[wall-k*.42,f+y],[wall-k*.42,f+y+.05],[wall-k*.47,f+y+.05],[wall-k*.47,f+y]],0xc5cacc)
    // Fluted band, then the soffit. Its back keeps the tracks enclosed.
    const x=(u:number)=>edge+k*u,top=height(edge+k*.95)-.14
    b.sweep('base',a,z,[[x(.06),head],[x(.06),height(x(.06))]],0x8f9493)
    b.sweep('base',a,z,[[x(.3),head],[x(.3),f+3.6],[x(.62),f+3.68],[x(1.08),f+4.02],[x(1.33),f+4.52],[x(1.36),f+5.1],[x(1.2),f+5.7],[x(.95),top]],white,1)
    for(let j=0;j<4;j++)b.sweep('base',a,z,[[x(.31),head+.08+j*.15],[x(.345),head+.115+j*.15],[x(.31),head+.15+j*.15]],0xa9adad)
    const bays=Math.round((z-a)/6.3),step=(z-a)/bays
    for(let i=0;i<bays;i++){
      const d=a+(i+.5)*step,q=wall-k*.75
      b.pole('steel',d,wall-k*.44,f+.52,.025,1.04,0xc5cacc)
      // Lighting arms bolted to the columns.
      b.box('paint',d,wall-k*1.5,f+3.62,2.1,.07,.09,white)
      for(const o of [-1,1])b.box('lamp',d+o*.12,wall-k*1.9,f+3.56,1.15,.05,.07,0xf4f6f2)
      if(Math.abs(d-st.d)<8.5)continue
      if(i%3===0){
        // Four stone cubes with timber tops in a row (photo 46909).
        stools(b,d+step/2,q,f,4,0x876549)
      }
      if(i%4===1)crossBoard(b,labels.platform,d+1.2,m,f+2.8,2.3,.46,height(m)-.25)
      if(i%4===3)crossBoard(b,i%8===3?labels.led:labels.exit,d+1.2,m,f+2.8,2.1,.46,height(m)-.25)
      // The rounded station sign stands off the glazing.
      if(i%4===2){
        b.box('base',d+step/2,wall-k*.36,f+1.72,.07,.6,2.7,0x3d4852)
        b.face(labels.nameFor(k*st.side>0),d+step/2,wall-k*.405,f+1.72,2.5,.5,-k*HALF)
      }
    }
  }
}
