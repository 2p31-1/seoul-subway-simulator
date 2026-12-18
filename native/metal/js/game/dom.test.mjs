import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Document,Event,snapshot} from './dom.js'

const body=html=>{
  const {body}=new Document()
  body.innerHTML=html
  return body
}
test('템플릿의 속성, 문자 참조, 단독 태그와 SVG를 읽는다',()=>{
  const el=body('<a title="a &quot;b&quot;" data-run-id=7 hidden>1 &lt; 2 &amp;&#39;</a><svg><path d="M 1 2"/><g/></svg><input type="time" value="07:30"><br>끝')
  const a=el.querySelector('a')
  assert.equal(a.title,'a "b"')
  assert.equal(a.dataset.runId,'7')
  assert.equal(a.textContent,"1 < 2 &'")
  assert.ok(a.hidden)
  assert.equal(el.querySelector('svg').children.length,2)
  assert.equal(el.querySelector('input').valueAsNumber,7.5*3600000)
  assert.equal(el.childNodes.at(-1).data,'끝')
  const again=body(el.innerHTML)
  assert.equal(again.innerHTML,el.innerHTML)
})
test('자손, 목록과 속성 선택자',()=>{
  const el=body('<div id="x" class="a b"><p><button data-act="go" disabled>1</button></p><button>2</button></div>')
  const text=s=>el.querySelectorAll(s).map(b=>b.textContent).join()
  assert.equal(text('#x button'),'1,2')
  assert.equal(text('.a.b p button,[data-act=none]'),'1')
  assert.equal(text('button[data-act="go"]'),'1')
  assert.equal(text('p #x button'),'')
  assert.throws(()=>el.querySelector('p > button'))
  assert.equal(el.querySelector('button').closest('.b').id,'x')
})
test('선택 상자는 값, 순번과 비활성 항목을 구분한다',()=>{
  const select=body('<select><option value="">전체<option value="a">A</option><option value="b">B</option></select>').querySelector('select')
  assert.equal(select.options.length,3)
  assert.equal(select.value,'')
  select.value='b'
  assert.equal(select.selectedIndex,2)
  assert.equal(select.selectedOptions[0].textContent,'B')
  select.value='none'
  select.options[0].disabled=true
  assert.equal(select.value,'a')
})
test('이벤트는 위로 전달되고 중단할 수 있다',()=>{
  const el=body('<form method="dialog"><button><b>x</b></button></form>'),seen=[]
  el.addEventListener('click',()=>seen.push('body'))
  const button=el.querySelector('button')
  button.onclick=()=>seen.push('button')
  button.addEventListener('click',e=>{seen.push('once');e.stopPropagation()},{once:true})
  el.querySelector('b').click()
  el.querySelector('b').click()
  assert.deepEqual(seen,['button','once','button','body'])
  assert.ok(new Event('x').bubbles)
})
test('화면 자료에는 보이는 요소만 들어간다',()=>{
  const el=body('<b hidden>a</b><dialog>b</dialog><i style="width: 3px">c</i>')
  assert.deepEqual(snapshot(el).c.map(c=>[c.t,c.s,c.c]),[['i',{width:'3px'},['c']]])
})
