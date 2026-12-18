// 앱의 WKWebView가 여는 페이지. 웹판을 고치지 않고 실행하며, 장면만 그리지 않고
// 묶음(.scn)으로 앱에 보낸다. 앱은 투명한 이 페이지 아래의 Metal 레이어에 그린다.
// 주소에 pose가 있으면 게임 대신 비교 포즈 하나(scripts/parity/poses.json)를 연다.
import './browser.js'
import {post} from './link.js'

const pose=new URLSearchParams(location.search).get('pose')
if(pose)await (await import('./pose.js')).show(JSON.parse(pose))
else await import('../../../src/seoul/main.ts')
void post('loaded')
