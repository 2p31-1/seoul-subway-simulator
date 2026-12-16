// Carry the game's indexed, vertex-coloured riders into the native build.
// Each outfit is uploaded once and shared by every station and direction.
import {writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {Color} from 'three'
import {commuter} from '../../../src/scene/passengers.ts'

// Only the source knows which pieces move with the skull. Reorder the
// indices, not the vertices, so the web and Metal attributes stay identical.
function partition(model){
  const indices=model.index.array,[first,end]=model.userData.gaze
  const head=indices.slice(first,end),split=indices.length-head.length
  indices.copyWithin(first,end)
  indices.set(head,split)
  return split
}

const chunks=[],splits=[]
for(let id=0;id<10;id++){
  const model=commuter(id,false)
  splits.push(partition(model))
  const {position,normal,color}=model.attributes
  const buf=Buffer.alloc(8+position.count*28+model.index.count*4)
  buf.writeUInt32LE(position.count,0)
  buf.writeUInt32LE(model.index.count,4)
  const tint=new Color()
  for(let i=0;i<position.count;i++){
    const off=8+i*28
    for(let k=0;k<3;k++){
      buf.writeFloatLE(position.array[i*3+k],off+k*4)
      buf.writeFloatLE(normal.array[i*3+k],off+12+k*4)
    }
    buf.writeUInt32LE(tint.fromBufferAttribute(color,i).getHex(),off+24)
  }
  for(let i=0;i<model.index.count;i++)
    buf.writeUInt32LE(model.index.getX(i),8+position.count*28+i*4)
  chunks.push(buf)
  model.dispose()
}
writeFileSync(join(process.argv[2],'commuters.bin'),Buffer.concat(chunks))
// Keep the indexed mesh format intact; only native gaze needs these offsets.
writeFileSync(join(process.argv[2],'commuter-splits.json'),JSON.stringify(splits))
