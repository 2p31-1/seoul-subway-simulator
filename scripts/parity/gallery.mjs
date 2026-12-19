import {writeFile} from 'node:fs/promises'
const escape=s=>String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('"','&quot;')
const num=(v,n=3)=>v===undefined?'–':v.toFixed(n)
const place=p=>`${p.route} ${p.station} ${p.dir>0?'+':'−'} ${p.offset>=0?'+':''}${p.offset}m · ${p.view}${p.screen?' · '+p.screen:''} · ${p.time} ${p.weather}`

// Runs before the earlier scenery was removed name a camera instead.
const by=info=>info.live?'웹 코드를 실행하는 앱 전체':info.native?'앱 전체':info.scene?'장면 '+info.scene:info.camera?'카메라 '+info.camera:'이식한 장면'

export async function writeGallery(out,results,info){
  const tags=[...new Set(results.flatMap(r=>r.pose.tags))].sort()
  const rows=results.map(r=>{
    const m=r.metrics??{},p=r.pose
    return `<article data-tags="${escape(p.tags.join(' '))}" data-score="${m.layout??-1}"><h2 id="${p.id}">${p.id}</h2>
<p>${escape(place(p))}${p.note?' — '+escape(p.note):''}<br>${r.error?'<b class=bad>오류 '+escape(r.error)+'</b>':
`SSIM ${num(m.ssim)} · 구도 ${num(m.layout)} · ΔE ${num(m.deltaE,1)} · MAE ${num(m.mae,1)}`}
${r.missing.length?'<b class=bad>미구현 '+escape(r.missing.join(', '))+'</b>':''}</p>
${r.error&&!r.images?'':`<a href="${p.id}/compare.jpg"><img loading="lazy" src="${p.id}/compare.jpg" alt="${p.id}"></a>
<nav><a href="${p.id}/web.jpg">웹</a> ${r.metrics?`<a href="${p.id}/metal.jpg">Metal</a> <a href="${p.id}/diff.jpg">차이</a>`:''} ${r.before?`<a href="${escape(r.before)}">이전 Metal</a>`:''}</nav>`}</article>`
  }).join('\n')
  await writeFile(out+'/index.html',`<!doctype html><html lang="ko"><meta charset="utf-8"><title>웹·Metal 비교 ${escape(info.id)}</title>
<style>body{background:#12171e;color:#e8edf2;font:15px system-ui;margin:24px}img{width:100%;max-width:1800px;display:block}h2{margin:28px 0 4px;font-size:18px}p{margin:4px 0;color:#b7c2cd}a{color:#8dc8ff}.bad{color:#ffc069}button{margin:2px}article[hidden]{display:none}</style>
<h1>웹·Metal 비교 ${escape(info.id)}</h1><p>웹 ${escape(info.web)} · Metal ${escape(info.revision)} · ${escape(by(info))} · ${results.length}개</p>
<div><button data-tag="">전체</button>${tags.map(t=>`<button data-tag="${t}">${t}</button>`).join('')}<button id="sort">구도 점수 낮은 순</button></div>
${rows}
<script>const list=[...document.querySelectorAll('article')];onclick=e=>{const t=e.target.dataset?.tag
if(t!==undefined)for(const a of list)a.hidden=!!t&&!a.dataset.tags.split(' ').includes(t)
if(e.target.id==='sort')document.body.append(...list.sort((a,b)=>a.dataset.score-b.dataset.score))}</script></html>`)
  await writeFile(out+'/summary.md',`# 웹·Metal 비교 ${info.id}\n\nMetal ${info.revision} · ${by(info)}\n\n| 포즈 | 조건 | SSIM | 구도 | ΔE | 명도 웹→Metal | 미구현·오류 |\n| --- | --- | ---: | ---: | ---: | --- | --- |\n`+
    results.map(r=>{const m=r.metrics??{};return `| ${r.pose.id} | ${place(r.pose)} | ${num(m.ssim)} | ${num(m.layout)} | ${num(m.deltaE,1)} | ${m.lightness?.map(v=>v.toFixed(0)).join('→')??'–'} | ${[...r.missing,r.error?.replaceAll('\n',' ').replaceAll('|','/')].filter(Boolean).join(', ')} |`}).join('\n')+'\n')
}
