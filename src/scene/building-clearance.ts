import {corrected,type Roads} from './road-grade.ts'
import type {SeoulBlock} from './seoul-facades.ts'
import {onHanyangHill} from './hanyang-seoul.ts'
import {campusLinks} from './campus.ts'

// All polygons use the same local offsets as seoul-buildings. Keep the
// building key, floor count, shop records and apartment identity intact.
function outline([,,w,l,yaw,,,,,ring]:SeoulBlock){
  if(ring)return ring
  const c=Math.cos(yaw*.001)/2,s=Math.sin(yaw*.001)/2
  const a=w*c,b=w*s,d=l*s,e=l*c
  return [-a+d,-b-e,a+d,b-e,a-d,b+e,-a-d,-b+e]
}

export function insideBuilding(row:SeoulBlock,x:number,z:number){
  const [cx,cz,w,l,yaw,,,,,ring]=row
  x-=cx;z-=cz
  if(Math.max(Math.abs(x),Math.abs(z))>(w+l)*.5+2)return false
  if(!ring){
    const c=Math.cos(yaw*.001),s=Math.sin(yaw*.001)
    return Math.abs(x*c+z*s)<=w*.5&&Math.abs(z*c-x*s)<=l*.5
  }
  let inside=false
  for(let i=0,j=ring.length-2;i<ring.length;j=i,i+=2){
    const a=ring[i+1],b=ring[j+1]
    if((a>z)!==(b>z)&&x<ring[i]+(ring[j]-ring[i])*(z-a)/(b-a))inside=!inside
  }
  return inside
}

function clip(p:number[],nx:number,nz:number,h:number,single=false){
  const out:number[]=[]
  let crossings=0
  for(let i=0,j=p.length-2;i<p.length;j=i,i+=2){
    const a=nx*p[j]+nz*p[j+1]-h,b=nx*p[i]+nz*p[i+1]-h
    if(a*b<0){
      // A half-plane can split a U-shaped footprint into separate wings.
      // Never join those pieces with a self-intersecting roof.
      if(single&&++crossings>2)return []
      const t=a/(a-b)
      out.push(p[j]+t*(p[i]-p[j]),p[j+1]+t*(p[i+1]-p[j+1]))
    }
    if(b>=0)out.push(p[i],p[i+1])
  }
  return out
}

function area(p:number[]){
  let sum=0
  for(let i=0,j=p.length-2;i<p.length;j=i,i+=2)sum+=p[i]*p[j+1]-p[j]*p[i+1]
  return Math.abs(sum)*.5
}

// Test the finite carriageway first. Extending every tangent into the
// neighbouring block would cut off houses on bends and at T-junctions.
export function fitBuilding(row:SeoulBlock,roads:Roads):SeoulBlock{
  const [x,z,w,l]=row
  const campus=onHanyangHill(x,z)
  const radius=Math.hypot(w,l)*.5+1,reach=radius+44
  let ring:number[]|undefined
  for(let i=Math.floor((x-reach)/250);i<=Math.floor((x+reach)/250);i++){
    for(let j=Math.floor((z-reach)/250);j<=Math.floor((z+reach)/250);j++){
      const rows=roads[i+','+j]
      if(!rows)continue
      for(const road of corrected(rows)){
        const [a,b,u,v,width,bridge]=road
        const walk=road[6]===0&&road[7]===0
        if(bridge||walk&&!(campus&&campusLinks.has(road)))continue
        // Projecting apartment stairwells reach 1.32 m beyond the facade.
        const projection=row[6]===1&&row[5]>18?1.6:.65
        const edge=width*.5+projection+(campus&&road[24]&&!road[8]?(width>=10?2.66:1.74):0)
        if(x+radius+edge<Math.min(a,u)||x-radius-edge>Math.max(a,u)||
           z+radius+edge<Math.min(b,v)||z-radius-edge>Math.max(b,v))continue
        const length=Math.hypot(u-a,v-b)
        if(length<.1)continue
        const dx=(u-a)/length,dz=(v-b)/length
        const from=(a-x)*dx+(b-z)*dz,to=from+length
        const lateral=(a-x)*dz-(b-z)*dx,sign=lateral<0?-1:1
        if(from>=radius||to<=-radius||Math.abs(lateral)>=radius+edge)continue
        const p=ring??outline(row)
        const nx=-dz*sign,nz=dx*sign,h=edge-Math.abs(lateral)
        const span=clip(clip(p,dx,dz,from),-dx,-dz,-to)
        if(!span.length||area(clip(clip(span,-nx,-nz,-h),nx,nz,h-2*edge))<.01)continue
        let best=clip(p,nx,nz,h,true)
        // The mapped campus steps can bisect a coarse building rectangle.
        // Keep the larger wing even if the centre lies on the other side.
        if(walk){
          const other=clip(p,-nx,-nz,edge+Math.abs(lateral),true)
          if(area(other)>area(best))best=other
        }
        // At a road end the short return can preserve more of the facade.
        // Adjacent pieces of the same aligned street should produce one
        // continuous wall, not a notch at every centreline sample.
        const yaw=row[4]*.001
        const along=Math.abs(dx*Math.cos(yaw)+dz*Math.sin(yaw))
        if((from>0||to<0)&&(along<.96||area(best)<area(p)*.35)){
          const end=from>0?clip(p,-dx,-dz,-from+.1,true):clip(p,dx,dz,to+.1,true)
          if(area(end)>area(best))best=end
        }
        // Avoid slivers on real covered passages and mapped podiums.
        if(area(best)>=Math.max(12,w*l*.23))ring=best
      }
    }
  }
  if(!ring)return row
  const result:SeoulBlock=[...row]
  result[9]=ring
  return result
}
