// Carry the game's indexed, vertex-coloured riders into the native build.
// Each outfit is uploaded once and shared by every station and direction.
import {writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {Color} from 'three'
import {commuter} from '../../../src/scene/passengers.ts'

// Keep connected pieces intact (notably long hair and the mask straps).
// The collar and shoulders end below 1.46 m on the standing models.
function partition(model){
  const y=model.attributes.position,indices=model.index.array
  const head=Array.from({length:y.count},(_,i)=>y.getY(i)>1.46)
  let changed=true
  while(changed){
    changed=false
    for(let i=0;i<indices.length;i+=3){
      const a=indices[i],b=indices[i+1],c=indices[i+2]
      if(head[a]===head[b]&&head[b]===head[c])continue
      head[a]=head[b]=head[c]=true
      changed=true
    }
  }
  const body=[],face=[]
  for(const i of indices)(head[i]?face:body).push(i)
  indices.set(body)
  indices.set(face,body.length)
  return body.length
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
