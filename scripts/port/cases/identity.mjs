// 노선 이름표와 한국어 문구.
import {displayCode,displayLine,displayText,operatorSvg,drawMark,drawOperator} from '../../../src/identity.ts'
import {korean,signText} from '../../../src/seoul/ko.ts'
import {seoulLabel,stock} from '../../../src/seoul/stock.ts'
import {network} from '../fixture.mjs'

const codes=[...Object.keys(stock),...Object.keys(await network()),'A01','S01','M05','Mb03','G','T-12','133','P142','X9','211-3']
const texts=['東京メトロ銀座線 A01 行き','Toei Subway asakusa line TOEI','Fライナー 丸の内線 G09','서울 A01 S03-2 Mb-05','xA01','Marunouchi Branch Line','Tokyo metro']
const phrases=[['渋谷行','x'],['3 号車','y'],['上野 に到着','z'],['次停車','a'],['駅','b'],['発車まで 5 秒','c'],['停止位置まで 3m','d'],
  ['ブレーキ　目安 2','e'],['1호선','f'],['수원','g'],['運転室','Cab 3'],['運転室','Cabin'],['x','12 m deep'],['x','3 m above ground'],['q','Doors open'],
  ['q','Coast'],['q','FWD     OFF     REV'],['q','Show HUD']]
const signs=['出口','3号車','左側のドア','渋谷 方面','上野 行き','駅のご案内','右側のドア','停','서울','号車　優先席']
const ops=paint=>{
  const c=document.createElement('canvas');c.width=c.height=128
  paint(c.getContext('2d'))
  return JSON.stringify(c.recorder.log)
}
export default {
  codes:()=>({input:codes,output:codes.map(c=>[displayCode(c),displayLine(c),operatorSvg(c)])}),
  labels:()=>({input:Object.keys(stock),output:Object.entries(stock).map(([c,[series,cars,color,body,band,accent,seats]])=>[seoulLabel(c),series,cars,color,body,band,accent,seats])}),
  texts:()=>({input:texts,output:texts.map(displayText)}),
  korean:()=>({input:phrases,output:phrases.map(p=>korean(...p))}),
  signs:()=>({input:signs,output:signs.map(signText)}),
  marks:()=>{
    const list=['K1','Kc','Ko','A01','M05','G','Mb','211-3','P142','KcS'].flatMap(c=>[[c,false],[c,true]])
    return {input:list,output:list.map(([c,led])=>ops(p=>drawMark(p,c,60,60.5,33,'#ff9131',led)))}
  },
  operators:()=>({input:['K1','Ko','A','G'],output:['K1','Ko','A','G'].map(c=>ops(p=>drawOperator(p,c,60,60.5,33)))}),
}
