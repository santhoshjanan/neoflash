// Design study. All edits live only in this tab.
const empty=['','#looks','#empty','#setup-retry','#new-writer','#my-shelf','#return'].includes(location.hash);
const sampleText=$('bodytext').innerHTML, sampleOutline=$('outline').innerHTML;
const illustrations=['ferry','rain','atlas','bird','house','leaves','moon'];
function draft(title,art,words=0,goal=0,chapter='Chapter One',opening=''){
 return {title,art,words,goal,chapter,opening}
}
const ferry=draft('The Last Ferry','ferry',42600,60000,'The Letter');
ferry.content=sampleText;
let current=empty?null:ferry,dragged=null;
const library=[{name:'Works in Progress',books:empty?[]:[
 ferry,draft('മഴക്കാലം','rain',21900,50000,'മഴ','മഴ തുടങ്ങിയപ്പോൾ അവൾ ജനൽ തുറന്നു.'),
 draft('A Map of Silence','atlas',8200,40000,'The Surveyor','The map was accurate in every detail except one. It showed a road where the sea should have been.'),
 draft('The Night Heron','bird',36200,42000,'Low Tide','The heron came to the pier every evening just before the lamps came on.')
]}];
if(!empty)library.push({name:'Short Stories',books:[
 draft('The Empty House','house',4630,0,'The Key','On the fifth day, a letter arrived for the house itself.'),
 draft('ഇലകൾ','leaves',3100,0,'ഇലകൾ','കാറ്റിൽ ഇലകൾ പതുക്കെ ഇളകി.'),
 draft('Small Orbits','moon',2850,0,'The Telescope','Every summer my brother moved his telescope a little closer to the edge of the roof.')
]});
function el(tag,cls,value){const n=document.createElement(tag);n.className=cls;if(value!==undefined)n.textContent=value;return n}
function action(label,cls,fn){const n=el('button',cls,label);n.type='button';n.onclick=fn;return n}
function author(){return $('pen').value.trim()||$('author').value.trim()||(['','#looks','#setup-retry','#new-writer','#my-shelf','#return'].includes(location.hash)?'Anonymous':'Mira Joseph')}
function promptName(title,initial,done,accept){
 const d=$('editItem');d.replaceChildren();
 const heading=el('h2','',title),form=el('form',''),field=el('input','');
 field.required=true;field.maxLength=72;field.value=initial;field.setAttribute('aria-label',title);
 const buttons=el('div','actions');buttons.append(action('Cancel','',()=>d.close()),el('button','primary',accept));
 form.append(heading,field,buttons);d.append(form);
 form.onsubmit=e=>{e.preventDefault();if(!field.value.trim())return;d.close();done(field.value.trim());};
 d.showModal();field.select()
}
function createShelf(){promptName('New shelf','',name=>{library.push({name,books:[]});$('query').value='';renderShelf();$('racks').lastChild.scrollIntoView({block:'nearest'})},'Add shelf')}
function createBook(r){promptName('Book title','',title=>{let b=draft(title,illustrations[library.flatMap(x=>x.books).length%illustrations.length]);r.books.push(b);$('query').value='';openDraft(b)},'Create book')}
function openDraft(b){
 if(b.journey)return void(location.href='studio.html#book');
 if(b.missing)return missingBook(library.find(r=>r.books.includes(b)),b);
 current=b;
 document.querySelector('#studio header .center').textContent=b.title;
 document.querySelector('#heading h2').textContent=b.chapter==='Chapter One'?'':b.chapter;
 const body=$('bodytext');body.replaceChildren();
 if(b.content!==undefined)body.innerHTML=b.content;
 else if(b.opening){const p=el('p',/^[ഀ-ൿ]/.test(b.opening)?'':'opening');for(const run of b.opening.split(/([ഀ-ൿ]+(?:[\s,.!?]+[ഀ-ൿ]+)*)/)){if(!run)continue;if(/[ഀ-ൿ]/.test(run)){const s=el('span','',run);s.lang='ml';p.append(s)}else p.append(run)}body.append(p)}
 $('outline').innerHTML=b===ferry?sampleOutline:'<p>1 &nbsp; Chapter One</p>';
 status('Preview only',true);tab=b.content!==undefined||b.opening?0:plot?2:0;go('studio');
 if(!b.opening&&!b.content&&!plot)body.focus()
}
function moveBook(book,r,before){
 if(book===before)return;
 const from=library.find(x=>x.books.includes(book));if(!from)return;
 from.books.splice(from.books.indexOf(book),1);r.books.splice(before?r.books.indexOf(before):r.books.length,0,book);renderShelf()
}
function menu(r,b){
 const d=$('editItem');d.replaceChildren(el('h2','',b?b.title:r.name));
 const item=(txt,fn)=>{const n=action(txt,'shelf-edit',()=>{d.close();fn();if(b&&!d.open&&view==='shelf')focusBook(b)});d.append(n);return n};
 item(b?'Rename book':'Rename shelf',()=>promptName(b?'Book title':'Shelf name',b?b.title:r.name,name=>{if(b)b.title=name;else r.name=name;renderShelf()},'Rename'));
 const list=b?r.books:library,k=list.indexOf(b||r);
 for(const offset of [-1,1]){
 const label=b?(offset<0?'Move left':'Move right'):(offset<0?'Move up':'Move down');
 item(label,()=>{list.splice(k+offset,0,list.splice(k,1)[0]);renderShelf()}).disabled=!list[k+offset]
 }
 if(b){item('Change cover',()=>{b.art=illustrations[(illustrations.indexOf(b.art)+1)%illustrations.length];renderShelf()});
 for(const other of library)if(other!==r)item('Move to '+other.name,()=>moveBook(b,other))}
 if(b?.path){d.append(el('p','path',b.path));if(b.missing)item('Locate…',()=>locate(b));item('Remove from Bookshelf',()=>removeLink(r,b));d.append(el('p','note','Removing the book never deletes the file.'))}
 d.append(action('Close','',()=>d.close()));d.showModal()
}
function focusBook(b){const n=[...document.querySelectorAll('.jacket')].find(n=>n.book===b);(n||$('query')).focus()}
function cover(r,b){
 const tile=el('div','tile'),j=action('',b.missing?'jacket missing':'jacket',()=>openDraft(b)),tag=b.missing?'File not found':place(b);
 j.book=b;
 j.style.backgroundImage='url('+b.art+'.svg)';
 if(b.art==='bird')j.style.setProperty('--type','#2e281f');
 const ml=/[ഀ-ൿ]/.test(b.title),ttl=el('span','ttl'+(ml?' ml':''),b.title);
 j.append(ttl,el('span','by',author()));if(tag)j.append(el('span','tag',tag));
 if(b===current)j.append(el('span','mark'));
 if(b.goal){const bar=el('span','progress'),fill=el('i','');fill.style.width=100*Math.min(b.words/b.goal,1)+'%';bar.append(fill);j.append(bar)}
 j.title=b.title+(b===current?' · Last opened':'')+' · '+b.words.toLocaleString('en-US')+(b.goal?' / '+b.goal.toLocaleString('en-US'):'')+' words'+(b.path?' · Linked text file, '+b.path:b.copy?' · Working copy':'')+(b.missing?' · File not found':'');
 j.setAttribute('aria-label',j.title);j.draggable=true;
 j.ondragstart=e=>{dragged=b;e.dataTransfer.setData('text/plain',b.title)};
 j.ondragend=()=>{dragged=null;document.querySelectorAll('.over').forEach(n=>n.classList.remove('over'))};
 j.ondrop=e=>{if(dragged){e.preventDefault();e.stopPropagation();moveBook(dragged,r,b)}};
 j.oncontextmenu=e=>{e.preventDefault();menu(r,b)};
 j.onkeydown=e=>{if(e.key==='F10'&&e.shiftKey){e.preventDefault();menu(r,b)}};
 tile.append(j);return tile
}
function fitTitles(){
 document.querySelectorAll('.ttl').forEach(t=>{
 if(!t.clientHeight)return;
 t.classList.remove('long','clamp');t.style.fontSize='';let size=parseFloat(getComputedStyle(t).fontSize);
 const over=()=>t.scrollHeight>t.clientHeight+1,shrink=()=>{while(over()&&size>12)t.style.fontSize=(size=Math.max(12,size-1))+'px'};
 shrink();if(over())t.classList.add('long');if(over())t.classList.add('clamp')
 })
}
function renderShelf(){
 const racks=$('racks'),q=$('query').value.trim().toLowerCase();racks.replaceChildren();$('by').textContent=author();
 for(const r of library){
 const books=r.books.filter(b=>!q||b.title.toLowerCase().includes(q)||r.name.toLowerCase().includes(q));
 if(q&&!books.length)continue;
 const rack=el('section','rack'),row=el('div','labelrow'),rail=el('div','books');
 const more=action('···','more',()=>menu(r));more.setAttribute('aria-label','Options for '+r.name);
 row.append(action(r.name,'name',()=>menu(r)),el('span','total',books.length===1?'1 book':books.length+' books'),more);
 rail.ondragover=e=>{if(dragged){e.preventDefault();rail.classList.add('over')}};
 rail.ondragleave=e=>{if(!rail.contains(e.relatedTarget))rail.classList.remove('over')};
 rail.ondrop=e=>{e.preventDefault();if(dragged)moveBook(dragged,r)};
 for(const b of books)rail.append(cover(r,b));
 if(!q){let tile=el('div','tile'),add=action('','blank',()=>createBook(r));add.append(el('span','','+'),'New book');tile.append(add);rail.append(tile)}
 if(!library.some(x=>x.books.length)&&r===library[0]){
 const hint=el('div','emptyInfo');hint.append(el('h2','','Your first book starts here.'),el('p','','Choose New book to give it a working title. You can change it whenever you like.'));rail.append(hint)}
 rack.append(row,rail);racks.append(rack)
 }
 if(!racks.children.length){const no=el('div','noresults','No matching books. ');no.append(action('Clear search','',()=>{$('query').value='';renderShelf()}));racks.append(no)}
 fitTitles();document.fonts.ready.then(fitTitles)
}
$('query').oninput=renderShelf;
window.addEventListener('resize',()=>{if(view==='shelf')fitTitles()});
