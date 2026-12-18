// woodland.ts·fields.ts·farmland.ts에 넣는 입력. 실제 피복도·도로·수목 자료에 만든 땅과 막힌 칸을 더한다.
import fs from 'node:fs'
import {gunzipSync} from 'node:zlib'
import {decodeCover} from '../../../../src/seoul/cover.ts'

const read=name=>gunzipSync(fs.readFileSync(new URL('../../../../public/data/seoul-'+name+'.bin',import.meta.url)))
const bytes=read('cover')
export const cover=decodeCover(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength))
export const points=JSON.parse(read('woodland'))
export const roads=JSON.parse(read('streets'))[0]
/** 완만한 땅, 비닐하우스와 두렁의 경사 한계에 걸치는 땅, 작은 단차가 있는 땅. */
export const grounds=[
  (x,z)=>20+3*Math.sin(x*.0071+z*.0043),
  (x,z)=>14+9*Math.sin(x*.0043-z*.0031)+2*Math.cos(z*.011),
  (x,z)=>18+.02*x%.4+Math.floor(z/170)%2*.3]
/** 건축한계에 걸린 것으로 치는 칸. 반지름을 넓힌 정사각형의 왼쪽 위로 판정한다. */
export const floor=(x,z,w)=>(Math.floor((x-w)/70)+Math.floor((z-w)/90))%3===0?0:-Infinity
/** 4096 m 타일마다 걸치는 250 m 칸. */
export function* cells(keys){
  for(const k of keys){
    const [a,b]=k.split(',').map(Number),from=v=>Math.ceil(v*4096/250)
    for(let i=from(a);i<from(a+1);i++)for(let j=from(b);j<from(b+1);j++)yield [i,j]
  }
}
/** 음수·양수 좌표, 비닐하우스 밀도가 다른 평야와 강변을 고루 담는다. */
export const tiles=['1,-14','2,-14','1,-13','8,-4','9,-4','-7,-10','-1,20','0,8','12,7']
