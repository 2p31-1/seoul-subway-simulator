// farmland.ts: 비닐하우스·채소 이랑·접지 그림자의 인스턴스와 전곡 주택 터를 기록한다.
import {Color} from 'three'
import {farmStructures,jeongokLots,soilShade} from '../../../../src/scene/farmland.ts'
import {random} from '../../../../src/scene/geometry.ts'
import {cells,cover,floor,grounds,roads,tiles} from './flora.mjs'

/** Batch.add에 들어온 것을 Instance와 같은 15개 수로 모은다. */
function recorder(){
  const groups=new Map()
  return {kit:{has:()=>true},add(shape,key,matrix,color){
    const id=shape.id+key,m=matrix.elements,c=new Color(color)
    if(!groups.has(id))groups.set(id,{shape,key,instances:[]})
    groups.get(id).instances.push(m[0],m[1],m[2],m[4],m[5],m[6],m[8],m[9],m[10],m[12],m[13],m[14],c.r,c.g,c.b)
  },draws:()=>[...groups.values()].map(g=>({...g,instances:Float32Array.from(g.instances)}))}
}

export default {
  structures(keys=tiles){
    return grounds.map((ground,g)=>{
      const b=recorder()
      for(const [i,j] of cells(keys))farmStructures(b,{ground,onTrack:()=>false},cover,i,j,{floor})
      return {input:g,output:b.draws()}
    })
  },
  shades(){
    const b=recorder(),rng=random(5)
    for(let i=0;i<900;i++){
      const ground=grounds[i%3],x=(rng()-.5)*90000,z=(rng()-.5)*90000
      soilShade(b,{ground},x,ground(x,z),z,3+rng()*9)
    }
    return b.draws()
  },
  lots:()=>[{},roads].map(map=>Float64Array.from(jeongokLots(cover,map).flat()))
}
