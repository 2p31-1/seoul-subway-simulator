import {hanLayout,hanSiding} from './han.ts'
import {susaekRails} from './arex-west.ts'
import type {Course} from '../course.ts'
import {mappedAxes} from './mapped-roads.ts'
import {gapAt,proportions,sidingAt} from './way.ts'
import {seongsuCell,yardCell} from '../seoul/seongsu.ts'

const size=60
const cell=(a:number,b:number)=>a*4096+b
type Sample={x:number;z:number;roof:number;r:number;rail:number}

/** The scenery footprint files contain plan rectangles only. Limit the
 * vertical extent of those approximations using the two running clearances.
 * In particular a building over an underground station must end above it.
 * The physical course, elevations and train clearance are read-only here. */
export class Clearance{
  private bins=new Map<number,Sample[]>()
  constructor(c:Course){
    const top=proportions(c).roof+.83
    for(const junction of [seongsuCell(c,0,c.length),yardCell(c,-500,c.length+500)]){
      if(!junction)continue
      for(const row of junction.rows)for(const [x,y,z] of row){
        const k=cell(Math.floor(x/size),Math.floor(z/size))
        let entries=this.bins.get(k)
        if(!entries)this.bins.set(k,entries=[])
        entries.push({x,z,rail:y,roof:y+top,r:3.85})
      }
    }
    for(let d=-180;d<c.length+180;d+=3){
      const p=c.frame(d),s=c.nearest(d)
      const gap=gapAt(c,d)
      const station=Math.abs(s.d-d)<s.half+3
      const wide=c.line.code.startsWith('K1')&&(s.stop.code==='P155'||s.stop.code==='P168'),extra=wide?sidingAt(c,d):0
      const offsets=wide?[0,extra,gap-extra,gap]:station?[0,gap*.5,gap]:[0,gap]
      if(c.line.code==='Ke')offsets.push(...susaekRails(c,d))
      offsets.push(...mappedAxes(c,d))
      const han=hanLayout(c,d)
      if(han)offsets.push(...han.positions,...hanSiding(c,d))
      if(station&&s.side<0)offsets.push(-3.6,gap+3.6)
      for(const local of offsets){
        const dx=local*c.layoutSign(d)
        const x=p.x-p.dz*dx,z=p.z+p.dx*dx
        const k=cell(Math.floor(x/size),Math.floor(z/size))
        let entries=this.bins.get(k)
        if(!entries)this.bins.set(k,entries=[])
        entries.push({x,z,rail:p.y,roof:p.y+top,r:station?3.85:3.27})
      }
    }
  }
  adjacent(x:number,z:number){
    let distance=60,height=0
    const i=Math.floor(x/size),j=Math.floor(z/size)
    for(let a=i-1;a<=i+1;a++)for(let b=j-1;b<=j+1;b++){
      for(const p of this.bins.get(cell(a,b))??[]){
        const r=Math.hypot(p.x-x,p.z-z)
        if(r<distance){distance=r;height=p.rail}
      }
    }
    return {distance,height}
  }
  floor(x:number,z:number,w:number,l:number,rotation:number){
    if(!Number.isFinite(x+z+w+l+rotation))throw new RangeError("Invalid scenery footprint")
    const cs=Math.cos(rotation),sn=Math.sin(rotation)
    const ex=(Math.abs(cs)*w+Math.abs(sn)*l)*.5+4
    const ez=(Math.abs(sn)*w+Math.abs(cs)*l)*.5+4
    let y=-Infinity
    const right=Math.floor((x+ex)/size),last=Math.floor((z+ez)/size)
    for(let a=Math.floor((x-ex)/size);a<=right;a++){
      for(let b=Math.floor((z-ez)/size);b<=last;b++){
        const entries=this.bins.get(cell(a,b))
        if(!entries)continue
        for(const p of entries){
          const dx=p.x-x,dz=p.z-z
          if(Math.abs(dx*cs+dz*sn)>w*.5+p.r||Math.abs(dz*cs-dx*sn)>l*.5+p.r)continue
          if(p.roof>y)y=p.roof
        }
      }
    }
    return y
  }
}
