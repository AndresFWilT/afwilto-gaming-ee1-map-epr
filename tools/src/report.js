const b=[...document.querySelectorAll('figure button')],d=document.querySelector('dialog');let k=0;
function show(i){k=(i+b.length)%b.length;const s=b[k].firstElementChild,t=d.querySelector('img');t.src=s.src;t.alt=s.alt;d.querySelector('p').textContent=s.alt;if(!d.open)d.showModal()}
b.forEach((e,i)=>e.onclick=()=>show(i));d.querySelectorAll('.bar button').forEach(e=>e.onclick=()=>+e.dataset.d?show(k+ +e.dataset.d):d.close());
d.onclick=e=>{if(e.target===d)d.close()};addEventListener('keydown',e=>{if(d.open&&e.key==='ArrowRight')show(k+1);if(d.open&&e.key==='ArrowLeft')show(k-1)});