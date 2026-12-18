// 모든 노선. 갈아타는 노선을 찾는 모듈의 시험이 함께 읽는다.
import {network} from '../../fixture.mjs'
export default {all:async()=>({input:Object.values(await network()),output:null})}
