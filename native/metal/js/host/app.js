// 운행(js/game)과 장면(js/host)을 한 문맥에서 실행한다.
// Game이 시간과 입력을 진행하고 world.render()를 부르므로, 밖에서는
// game.tick(now,wall) 다음에 host.take()로 변경분만 가져간다.
import './dom.js'
import '../game/index.js'
import './index.js'
import {useWorld} from '../game/world.js'
useWorld((...args)=>host.adopt(new host.RailWorld(...args)))
