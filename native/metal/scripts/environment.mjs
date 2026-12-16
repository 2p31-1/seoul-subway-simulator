// Downsample the existing CC0 RGBE panoramas in linear radiance. Preserve
// highlights in half floats; lower mips soften rough reflections on Metal.
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
import {DataUtils,FloatType} from 'three'
import {HDRLoader} from 'three/addons/loaders/HDRLoader.js'

const layers=[]
for(const name of ['kloofendal_38d_partly_cloudy_puresky','qwantani_dusk_1_puresky','dresden_station_night']){
  const bytes=readFileSync(new URL(`../../../public/materials/${name}.hdr`,import.meta.url))
  let {width,height,data}=new HDRLoader().setDataType(FloatType).parse(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.length))
  if(width!==2*height||width<1024||(width&(width-1)))throw Error(`Unsupported panorama ${name}`)
  while(width>=16){
    if(width<=1024){
      const packed=new Uint16Array(data.length)
      for(let i=0;i<data.length;i++)packed[i]=DataUtils.toHalfFloat(Math.min(data[i],16))
      layers.push(Buffer.from(packed.buffer))
    }
    const next=new Float32Array(width*height)
    for(let y=0;y<height/2;y++)for(let x=0;x<width/2;x++){
      const a=(y*width+x)*8,b=a+width*4
      for(let i=0;i<4;i++)next[(y*width/2+x)*4+i]=(data[a+i]+data[a+4+i]+data[b+i]+data[b+4+i])*.25
    }
    data=next
    width/=2
    height/=2
  }
}
writeFileSync(join(process.argv[2],'environment.rgba16'),Buffer.concat(layers))
