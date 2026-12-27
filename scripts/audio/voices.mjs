// Append the voices of a derailment to the recorded bank. The four sources
// are published under CC0 1.0 on Freesound; see native/assets/licenses/audio.md.
//   node scripts/audio/voices.mjs <folder with the downloaded MP3 files>
import {execFileSync} from 'node:child_process'
import {readFileSync,writeFileSync} from 'node:fs'
import {join} from 'node:path'
const rate=24000,folder=process.argv[2]
const at=file=>new URL('../../native/assets/audio/'+file,import.meta.url)
/** Name, file, start and length in seconds, lowest and highest frequency. */
const parts=[
  ['panic','491405',.6,9.6,130,7600],['crowd','124022',.8,8.2,130,7200],
  ['scream','618112',.05,5.4,160,9000],['shout','556976',.42,2.45,110,8000],['cry','556976',3.72,2.9,110,8000]
]
const index=JSON.parse(readFileSync(at('regions.json'))),wav=readFileSync(at('field.wav'))
let head=12
while(wav.toString('latin1',head,head+4)!=='data')head+=8+wav.readUInt32LE(head+4)+wav.readUInt32LE(head+4)%2
head+=8
// Running it twice replaces the voices.
const gap=96
let end=Math.min(...parts.map(([name])=>(index.regions[name]?.[0]??Infinity)-gap),(wav.length-head)/4)
const pcm=[wav.subarray(head,head+end*4)]
for(const [name,file,start,length,low,high] of parts){
  const raw=execFileSync('ffmpeg',['-v','error','-ss',String(start),'-t',String(length),'-i',join(folder,file+'.mp3'),
    '-af',`highpass=f=${low},lowpass=f=${high},acompressor=threshold=0.18:ratio=2.5:attack=8:release=160`,'-ar',String(rate),'-ac','2','-f','s16le','-'],{maxBuffer:1<<28})
  const samples=new Int16Array(raw.buffer.slice(raw.byteOffset,raw.byteOffset+raw.byteLength-raw.byteLength%4)),frames=samples.length/2
  let sum=0,peak=0
  for(const v of samples){sum+=v*v;peak=Math.max(peak,Math.abs(v))}
  // Same loudness, without clipping.
  const gain=Math.min(.16*32768/Math.sqrt(sum/samples.length),.9*32768/peak)
  const out=Buffer.alloc(frames*4)
  for(let i=0;i<frames;i++){
    const edge=Math.min(1,i/(.02*rate),(frames-1-i)/(.12*rate))
    for(let k=0;k<2;k++)out.writeInt16LE(Math.round(samples[i*2+k]*gain*edge),i*4+k*2)
  }
  // Neighbours in the bank are kept apart, like the others.
  index.regions[name]=[end+=gap,frames]
  end+=frames
  pcm.push(Buffer.alloc(gap*4),out)
  console.log(name,(frames/rate).toFixed(2)+' s','gain',gain.toFixed(2))
}
const data=Buffer.concat(pcm),header=Buffer.from(wav.subarray(0,head))
header.writeUInt32LE(data.length,head-4);header.writeUInt32LE(head-8+data.length,4)
writeFileSync(at('field.wav'),Buffer.concat([header,data]))
writeFileSync(at('regions.json'),JSON.stringify(index,null,2)+'\n')
