document.querySelectorAll('.scrolled').forEach(e=>e.scrollTop=150);
JSON.stringify([...document.querySelectorAll('body *')].filter(e=>!e.parentElement.closest('svg')&&!['SCRIPT','STYLE','LINK'].includes(e.tagName)).map(e=>{let r=e.getBoundingClientRect(); const c=getComputedStyle(e);
  // Turned things have a larger outline; what counts is the box itself, which stays around the same middle.
  if(e.tagName==='svg'&&c.transform!=='none'){const p=e.parentElement,k=p.offsetWidth?p.getBoundingClientRect().width/p.offsetWidth:1,w=k*parseFloat(c.width),h=k*parseFloat(c.height); r={x:r.x+(r.width-w)/2,y:r.y+(r.height-h)/2,width:w,height:h}}
  return [e.tagName.toLowerCase(),e.getAttribute('class')||'',+r.x.toFixed(2),+r.y.toFixed(2),+r.width.toFixed(2),+r.height.toFixed(2),(e.children.length?'':e.textContent)]}))
