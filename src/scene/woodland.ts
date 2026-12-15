import {coverAt,type Cover} from '../seoul/cover.ts'
import {random} from './geometry.ts'

// Sparse WorldCover woodland gaps confirmed in July 2025 Sentinel-2 tiles.
// scripts/seoul/woodland.py excludes mapped buildings, roads and other land uses.
// Only the near 250 m tile owns these trees. SeoulLand.plant also checks
// the current track clearance, source roads, yards, water and terrain height.
export type Woodland=Record<string,[number,number][]>
type Plant=(x:number,z:number,height:number,width:number,seed:()=>number)=>void

export function woodland(points:Woodland,tiles:Cover,i:number,j:number,plant:Plant){
  const rows=points[i+','+j]
  if(!rows)return
  for(const [x,z] of rows){
    if(coverAt(tiles,x,z)!==2)continue
    const salt=Math.imul(x,71893)^Math.imul(z,193939)
    const seed=random(salt)
    const h=7.2+seed()*5.3
    const angle=seed()*2*Math.PI
    plant(x,z,h,Math.min(10,h*(.75+seed()*.37)),random(salt^0x146731))
    // The brush's furthest leaf is within 4.8 + .63*4.2 m of this cell
    // centre. Keep it inside the same checked 16 m WorldCover footprint.
    const n=seed()<.46?2:1
    for(let t=0;t<n;t++){
      const a=angle+t*2.4,r=3.9+seed()*.9
      plant(x+Math.cos(a)*r,z+Math.sin(a)*r,1.8+seed()*2.1,2.6+seed()*1.6,random(salt^(t+1)*99181))
    }
  }
}
