import {trip,courseInput} from '../../fixture.mjs'
// 2호선 성수역 둘레의 건축 한계는 네 갈래 선로의 자리를 함께 본다. Rust의 seoul_land 시험이 joined로 읽는다.
export const junction=async route=>{
  if(route!=='K2'&&route!=='K2S')return []
  const out=[]
  for(const key of ['K2','K2S'])for(const d of [1,-1])out.push(courseInput((await trip(key,0,d)).course))
  return out
}
