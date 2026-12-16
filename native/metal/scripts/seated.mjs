// Static seated poses need neither gait morphs nor a head/body split.
import {writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {Color} from 'three'
import {commuter} from '../../../src/scene/passengers.ts'

const vertices=[],indices=[],ends=[],tint=new Color()
let base=0
for(let id=0;id<10;id++){
  const model=commuter(id,true)
  const {position,normal,color}=model.attributes
  model.computeBoundingBox()
  const {min,max}=model.boundingBox
  if(max.x>.26||min.x<-.26||min.z<-.16||max.z>.58)throw Error(`Seat clearance: ${id}`)
  // Find the underside of the thighs over the seat, excluding the shins.
  let seat=Infinity
  for(let i=0;i<position.count;i++)
    if(position.getZ(i)<.16)seat=Math.min(seat,position.getY(i))
  if(!(seat>.35&&seat<.52))throw Error(`Thigh contact: ${id}`)
  const buf=Buffer.alloc(position.count*28)
  for(let i=0;i<position.count;i++){
    const off=i*28
    for(let k=0;k<3;k++){
      buf.writeFloatLE(position.array[3*i+k],off+k*4)
      buf.writeFloatLE(normal.array[3*i+k],off+12+k*4)
    }
    // Normalize the lower legs only: soles at 0, thigh contact at 46 cm.
    const y=position.getY(i)
    buf.writeFloatLE(y<seat ? .46*(y-min.y)/(seat-min.y) : .46+y-seat,off+4)
    buf.writeUInt32LE(tint.fromBufferAttribute(color,i).getHex(),off+24)
  }
  vertices.push(buf)
  for(const index of model.index.array)indices.push(base+index)
  ends.push(indices.length)
  base+=position.count
  model.dispose()
}
const out=process.argv[2]
writeFileSync(join(out,'seated.vertices'),Buffer.concat(vertices))
writeFileSync(join(out,'seated.indices'),Buffer.from(Uint32Array.from(indices).buffer))
writeFileSync(join(out,'seated.json'),JSON.stringify(ends))
