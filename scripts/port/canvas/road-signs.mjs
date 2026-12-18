import {drawRoadSign} from '../../../src/scene/road-signs.ts'
export default ({draw})=>{
  for(const key of ['speed|50','speed|100','overhead|강남대로|Gangnam-daero|신논현역','overhead|세종대로||','overhead|종로||동대문역','overhead|한강대로|Hangang-daero|',
    'street|테헤란로|Teheran-ro|','street|을지로||'])draw(key,512,64,c=>drawRoadSign(c,key)) // 전체를 지우는 호출은 기록되지 않아 넓게 둔다
}
