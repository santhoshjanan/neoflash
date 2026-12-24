// T2 walkthrough: studio, chapters and Outline. Fictional data, held in this tab only.
const $=id=>document.getElementById(id),root=document.body;
const KINDS=[['copyright','Copyright'],['dedication','Dedication'],['epigraph','Epigraph'],['contents','Contents'],['prologue','Prologue'],['part','Part'],['chapter','Chapter'],['unnumbered','Unnumbered Chapter'],['epilogue','Epilogue'],['acknowledgments','Acknowledgments'],['about','About the Author']];
const kindName=Object.fromEntries(KINDS),STORY=['chapter','unnumbered','prologue','epilogue'],BACK=['epilogue','acknowledgments','about'];
let serial=0;
const entry=(kind,title='',text='',note='',sections=[])=>({id:'e'+ ++serial,kind,title,text,note,sections});
const section=(title='',text='',note='')=>({id:'s'+ ++serial,title,text,note});

let book=[
 entry('dedication','','അമ്മയ്ക്ക്'),entry('contents'),entry('part','The River'),
 entry('chapter','The Letter','The last ferry left at six. By half past, the only sound on the water was the soft knock of a loose oar against the landing.\nMeera turned the envelope over. Her father had written just one line on the back.\n“മഴ പെയ്യും മുമ്പ് നീ വീട്ടിലെത്തണം.”\nShe read it twice. He had been gone eleven years, and still he worried that she might get caught in the rain.','Meera finds a letter from her father.'),
 entry('chapter','Across the River','The boatman did not ask where she was going. He looked at the envelope and untied the rope.','She crosses without knowing who waits there.',[section('The landing','A lamp stood on the far steps, already lit.','Someone has left a lamp.'),section('','','The boatman knows her name.')]),
 entry('chapter','മഴ','മഴ തുടങ്ങിയപ്പോൾ അവൾ ജനൽ തുറന്നു. The road below had already gone.','മഴയിൽ വഴി കാണാതാകുന്നു.'),
 entry('chapter','The House on the Hill','','The house is smaller than she remembers.'),
 entry('epilogue','','By spring the ferry had a new name.')
];
let selected=book[3].id,tab='manuscript',lastPoint=null;

function el(tag,cls='',text){const n=document.createElement(tag);if(cls)n.className=cls;if(text!==undefined)n.textContent=text;return n}
function button(label,cls,fn){const b=el('button',cls,label);b.type='button';b.onclick=fn;return b}
const isStory=c=>STORY.includes(c.kind);
const find=id=>{for(const c of book){if(c.id===id)return c;const s=c.sections.find(s=>s.id===id);if(s)return s}};
const owner=id=>book.find(c=>c.id===id||c.sections.some(s=>s.id===id));
const count=(c,kind)=>book.slice(0,book.indexOf(c)+1).filter(x=>x.kind===kind).length;
const roman=n=>{let r='';for(const [v,s] of [[10,'X'],[9,'IX'],[5,'V'],[4,'IV'],[1,'I']])while(n>=v){r+=s;n-=v}return r};
const mark=c=>c.kind==='chapter'?String(count(c,'chapter')):c.kind==='part'?roman(count(c,'part')):'❦';
const name=c=>c.kind==='chapter'?'Chapter '+mark(c):c.kind==='part'?'Part '+mark(c):kindName[c.kind];
function label(c){
 if(c.kind==='unnumbered')return c.title||'Untitled';
 if(c.kind==='chapter')return c.title?mark(c)+' · '+c.title:name(c);
 return name(c)+(c.title?': '+c.title:'')
}

// Malayalam runs get the Indic font, everything else the English font.
function runs(target,text){
 for(const part of text.split(/([\u0D00-\u0D7F\u200C\u200D]+(?:[\s,.!?]+[\u0D00-\u0D7F\u200C\u200D]+)*)/)){
  if(!part)continue;
  if(/[\u0D00-\u0D7F]/.test(part)){const s=el('span','',part);s.lang='ml';target.append(s)}else target.append(part)
 }
}
function field(cls,item,prop,hint,aria){
 const f=el('div',cls);f.dataset.key=item.id+':'+prop;f.contentEditable='true';f.spellcheck=false;
 f.setAttribute('role','textbox');f.setAttribute('aria-label',aria);
 if(prop==='text'){
  f.setAttribute('aria-multiline','true');
  for(const line of item.text.split('\n')){const p=el('p');line?runs(p,line):p.append(el('br'));f.append(p)}
  if(hint&&!item.text)f.dataset.hint=hint
 }else{runs(f,item[prop]);f.dataset.hint=hint}
 return f
}
const readField=(f,prop)=>prop!=='text'?f.textContent:[...f.children].some(n=>/^(P|DIV)$/.test(n.tagName))?[...f.childNodes].map(n=>n.textContent).join('\n'):f.textContent;

// Caret as entry, field, paragraph and offset, so it survives a redraw.
const fieldOf=n=>(n?.nodeType===1?n:n?.parentElement)?.closest('[data-key]');
function spot(f,node,offset){
 let para=node;while(para!==f&&para.parentNode!==f)para=para.parentNode;
 const r=document.createRange(),base=para;r.selectNodeContents(base);r.setEnd(node,offset);
 return [para===f?-1:[...f.childNodes].indexOf(para),r.toString().length]
}
function readPoint(){
 const s=getSelection(),f=fieldOf(s.anchorNode);
 if(!f||!f.contains(s.focusNode))return null;
 return {key:f.dataset.key,a:spot(f,s.anchorNode,s.anchorOffset),b:spot(f,s.focusNode,s.focusOffset)}
}
function place(f,[para,offset]){
 const base=para<0?f:f.childNodes[para]||f,walk=document.createTreeWalker(base,NodeFilter.SHOW_TEXT);let n,last=null;
 while(n=walk.nextNode()){last=n;if(offset<=n.length)return [n,offset];offset-=n.length}
 return last?[last,last.length]:[base,0]
}
function setPoint(point){
 const f=point&&document.querySelector('#'+tab+' [data-key="'+point.key+'"]');if(!f)return false;
 selected=point.key.split(':')[0];showSelected();
 f.focus({preventScroll:true});getSelection().setBaseAndExtent(...place(f,point.a),...place(f,point.b));
 f.closest('.entry,.line').scrollIntoView({block:'nearest'});lastPoint=point;return true
}
const endOf=(id,prop)=>{const v=find(id)[prop],lines=v.split('\n');const at=prop==='text'?[lines.length-1,lines.at(-1).length]:[-1,v.length];return {key:id+':'+prop,a:at,b:at}};
function backToPage(){
 if(setPoint(lastPoint))return;
 const c=owner(selected)||book.find(isStory);
 if(tab==='outline')return setPoint(endOf((isStory(c)?c:book.find(isStory)).id,'note'));
 setPoint(endOf((c.kind==='contents'?book.find(isStory):c).id,'text'))
}

// One history for typing and structure. Typing in one field is a single step.
let past=[],future=[],typing=null;
const capture=()=>({book:structuredClone(book),selected,tab,point:readPoint()||lastPoint});
function snapshot(){past.push(capture());future=[];typing=null}
function restore(from,to){
 if(!from.length)return toast('Nothing to '+(from===past?'undo':'redo')+'.');
 to.push(capture());const s=from.pop();book=s.book;selected=s.selected;tab=s.tab;typing=null;
 render();if(!setPoint(s.point))backToPage();changed()
}
const undo=()=>restore(past,future),redo=()=>restore(future,past);

function render(){
 $('manuscript').hidden=tab!=='manuscript';$('outline').hidden=tab!=='outline';
 for(const b of $('tabs').children)b.textContent.toLowerCase()===tab?b.setAttribute('aria-current','page'):b.removeAttribute('aria-current');
 tab==='manuscript'?drawPages():drawOutline();drawList();total()
}
function drawPages(){
 $('manuscript').replaceChildren(...book.map(c=>{
  const s=el('section','entry kind-'+c.kind);s.dataset.id=c.id;
  if(c.kind!=='unnumbered')s.append(el('div','num',name(c)));
  if(isStory(c)||c.kind==='part')s.append(field('title',c,'title','Title','Title of '+name(c)));
  if(c.kind==='contents'){s.append(el('ul','toc'));return s}
  s.append(field('body',c,'text','Write here',name(c)));
  for(const x of c.sections){
   s.append(el('div','break','***'));
   if(!x.text&&(x.title||x.note))s.append(el('p','ghost',x.title||x.note));
   s.append(field('body',x,'text','Write here','Section '+(x.title||x.note)))
  }
  return s
 }));drawContents()
}
function drawContents(){
 for(const list of document.querySelectorAll('.toc'))list.replaceChildren(...book.filter(c=>isStory(c)||['part','acknowledgments','about'].includes(c.kind)).map(c=>el('li','',label(c))))
}
function drawOutline(){
 const lines=[];
 for(const c of book){
  if(c.kind==='part'){const l=el('div','line part');l.append(el('span','mark',mark(c)),el('span','',label(c)));lines.push(l);continue}
  if(!isStory(c))continue;
  const add=(x,cls,m)=>{
   const l=el('div','line '+cls),cell=el('div');l.dataset.id=x.id;
   if(x.title)cell.append(el('strong','',x.title));
   cell.append(field('note',x,'note','What happens here…',(cls==='section'?'Section ':name(c)+' ')+(x.title||'')+' summary'));
   l.append(el('span','mark',m),cell);lines.push(l)
  };
  add(c,'chapter',mark(c));c.sections.forEach((s,i)=>add(s,'section',String.fromCharCode(97+i%26)))
 }
 $('outline').replaceChildren(...lines,el('p','keys','Enter adds a chapter. Tab makes a section. Shift+Tab makes it a chapter again. Backspace removes an empty entry. F6 leaves the outline.'));
 showSelected()
}
function drawList(){
 const rows=[];let inPart=false;
 const plus=at=>{const b=button('+','plus',()=>kindMenu(at,b));b.dataset.at=at;b.setAttribute('aria-haspopup','menu');b.setAttribute('aria-label',at<book.length?'Add before '+label(book[at]):'Add at the end');return b};
 book.forEach((c,i)=>{
  if(c.kind==='part')inPart=true;else if(BACK.includes(c.kind))inPart=false;
  const r=button('','row'+(inPart&&c.kind!=='part'?' inPart':''),()=>openEntry(c.id));
  r.dataset.id=c.id;r.draggable=true;
  r.append(el('b','',label(c)),el('small','',c.text.split('\n').find(Boolean)||c.note||(c.kind==='contents'?'Built from your chapters':'Empty')));
  r.onkeydown=e=>{if(e.altKey&&(e.key==='ArrowUp'||e.key==='ArrowDown')){e.preventDefault();move(c.id,e.key==='ArrowUp'?-1:1,true)}};
  drag(r,c);rows.push(plus(i),r)
 });
 $('list').replaceChildren(...rows,plus(book.length));showSelected()
}
function showSelected(){
 const c=owner(selected);
 document.querySelectorAll('.row').forEach(r=>r.dataset.id===c?.id?r.setAttribute('aria-current','true'):r.removeAttribute('aria-current'));
 document.querySelectorAll('.line').forEach(l=>l.classList.toggle('selected',l.dataset.id===selected))
}
function total(){
 const n=book.filter(isStory).flatMap(c=>[c,...c.sections]).map(x=>x.text.split(/\s+/).filter(Boolean).length).reduce((a,b)=>a+b,0);
 $('count').textContent=n.toLocaleString('en-US')+' words'
}
function openEntry(id){
 selected=id;tab='manuscript';render();const c=find(id);
 if(c.kind==='contents'){document.querySelector('.entry[data-id="'+id+'"]').scrollIntoView();document.activeElement.blur()}
 else setPoint({key:id+':text',a:[0,0],b:[0,0]});
 closeList()
}

// Structure
function insert(at,kind){
 snapshot();const c=entry(kind,'',kind==='copyright'?'Copyright © 2026 by Mira Joseph\nAll rights reserved.':'');
 book.splice(at,0,c);openEntry(c.id);changed()
}
function reorder(id,to){
 const from=book.findIndex(c=>c.id===id);if(from<0||from===to||to<0||to>=book.length)return false;
 snapshot();book.splice(to,0,book.splice(from,1)[0]);selected=id;render();changed();
 toast(label(find(id))+' moved to position '+(to+1)+' of '+book.length+'.');return true
}
function move(id,step,focusRow){
 const c=owner(id),point=readPoint()||lastPoint;reorder(c.id,book.indexOf(c)+step);
 if(focusRow)document.querySelector('.row[data-id="'+c.id+'"]').focus();else setPoint(point)
}
function drag(r,c){
 r.ondragstart=e=>{e.dataTransfer.setData('text/x-entry',c.id);r.classList.add('dragging')};
 r.ondragend=()=>document.querySelectorAll('.dragging,.before,.after').forEach(n=>n.classList.remove('dragging','before','after'));
 const after=e=>{const b=r.getBoundingClientRect();return e.clientY>b.top+b.height/2};
 r.ondragover=e=>{e.preventDefault();r.classList.toggle('after',after(e));r.classList.toggle('before',!after(e))};
 r.ondragleave=()=>r.classList.remove('before','after');
 r.ondrop=e=>{
  e.preventDefault();const id=e.dataTransfer.getData('text/x-entry');if(!id||id===c.id)return;
  let to=book.indexOf(c)+(after(e)?1:0);if(book.findIndex(x=>x.id===id)<to)to--;reorder(id,to)
 }
}
function outlineKey(e,f){
 const id=f.dataset.key.split(':')[0],x=find(id),c=owner(id),i=book.indexOf(c),j=c.sections.indexOf(x),point=readPoint();
 const done=(id)=>{selected=id;render();setPoint(endOf(id,'note'));changed()};
 if(e.key==='Enter'){
  e.preventDefault();if(e.shiftKey||e.altKey)return;snapshot();
  const above=j<0&&x.note.trim()&&point.a[1]===0&&point.b[1]===0,n=entry('chapter');
  book.splice(i+(above?0:1),0,n);done(n.id)
 }else if(e.key==='Tab'&&!e.shiftKey){
  e.preventDefault();
  if(j>=0){snapshot();const s=section();c.sections.splice(j+1,0,s);return done(s.id)}
  const into=book.slice(0,i).findLast(isStory);if(!into)return toast('The first line has to be a chapter.');
  // Title, summary and writing all move together.
  snapshot();const s=section(c.title,c.text,c.note);into.sections.push(s,...c.sections);book.splice(i,1);done(s.id)
 }else if(e.key==='Tab'){
  e.preventDefault();if(j<0)return;
  // Later sections follow, so the book keeps its order.
  snapshot();const rest=c.sections.splice(j).slice(1),n=entry('chapter',x.title,x.text,x.note,rest);book.splice(i+1,0,n);done(n.id)
 }else if(e.key==='Backspace'&&!x.note.trim()){
  e.preventDefault();
  if(x.text.trim()||x.title.trim()||(j<0&&c.sections.length))return toast('This entry still has a title, writing or sections. Nothing was removed.');
  if(j<0&&book.filter(isStory).length<2)return toast('A book needs at least one chapter.');
  snapshot();
  const prev=j>0?c.sections[j-1]:j===0?c:book.slice(0,i).findLast(isStory)||book.slice(i+1).find(isStory);
  j<0?book.splice(i,1):c.sections.splice(j,1);done(prev.sections?.length&&j<0&&book.indexOf(prev)<i?prev.sections.at(-1).id:prev.id)
 }else if(e.key==='ArrowUp'||e.key==='ArrowDown'){
  const all=[...document.querySelectorAll('#outline .note')],next=all[all.indexOf(f)+(e.key==='ArrowUp'?-1:1)];
  if(next){e.preventDefault();setPoint(endOf(next.dataset.key.split(':')[0],'note'))}
 }
}

// Saving is simulated. In #save-error the first Retry also fails.
let failures=location.hash==='#save-error'?2:0,saving;
function saveState(text,failed){
 $('state').textContent=text;$('saveState').classList.toggle('failed',!!failed);$('retry').hidden=$('saveAs').hidden=!failed
}
function save(){clearTimeout(saving);if(failures){failures--;saveState('! Not saved',true);return false}saveState('✓ Saved');return true}
function changed(){
 total();clearTimeout(saving);if($('saveState').classList.contains('failed'))return;
 saveState('Saving…');saving=setTimeout(save,600)
}
function retry(){if(save()){toast('');backToPage()}else toast('Still not saved. Your writing is safe in this window.')}
function saveAs(){
 const d=$('dialog'),form=el('form'),input=el('input'),row=el('div','actions'),ok=el('button','primary','Save');
 input.value='The Last Ferry';input.required=true;input.setAttribute('aria-label','File name');
 row.append(button('Cancel','',()=>d.close()),ok);form.append(input,row);
 form.onsubmit=e=>{e.preventDefault();failures=0;$('bookTitle').textContent=input.value.trim()||'Untitled';save();d.close()};
 d.replaceChildren(el('h2','','Save as'),form);d.onclose=backToPage;d.showModal();input.select()
}

// Quiet writing
const reveal=()=>root.classList.remove('quiet');
let toastTimer;
function toast(text){$('toast').textContent=text;clearTimeout(toastTimer);toastTimer=setTimeout(()=>$('toast').textContent='',5000)}
document.addEventListener('beforeinput',e=>{
 const f=fieldOf(e.target);if(!f)return;
 if(e.inputType==='historyUndo'||e.inputType==='historyRedo'){e.preventDefault();return}
 if(typing!==f.dataset.key){snapshot();typing=f.dataset.key}
});
document.addEventListener('input',e=>{
 const f=fieldOf(e.target);if(!f)return;
 const [id,prop]=f.dataset.key.split(':'),x=find(id);x[prop]=readField(f,prop);
 if(prop==='text')x.text.trim()?delete f.dataset.hint:f.dataset.hint='Write here';
 if(!x[prop]&&prop!=='text')f.replaceChildren();
 root.classList.add('quiet');drawList();if(prop==='title')drawContents();changed()
});
document.addEventListener('paste',e=>{
 const f=fieldOf(e.target);if(!f)return;e.preventDefault();snapshot();
 const text=e.clipboardData.getData('text/plain');
 document.execCommand('insertText',false,f.dataset.key.endsWith(':text')?text:text.replace(/\s+/g,' '))
});
document.addEventListener('pointermove',e=>{if(e.movementX||e.movementY)reveal()});
document.addEventListener('focusin',e=>{
 const f=fieldOf(e.target);
 if(f){const id=f.dataset.key.split(':')[0];if(find(id)){selected=id;showSelected()}}else if(e.target.closest('.chrome'))reveal();
 if(!e.target.closest('#chapters,#popup,#listButton'))closeList()
});
document.addEventListener('selectionchange',()=>{const p=readPoint();if(p)lastPoint=p});

// Chapter list
let wake;
function openList(){root.classList.add('listOpen');$('listButton').setAttribute('aria-expanded','true')}
function closeList(){root.classList.remove('listOpen');$('listButton').setAttribute('aria-expanded',String(root.classList.contains('pinned')))}
function focusList(){reveal();openList();(document.querySelector('.row[aria-current]')||document.querySelector('.row')).focus()}
function pin(on=!root.classList.contains('pinned')){root.classList.toggle('pinned',on);$('pin').setAttribute('aria-pressed',String(on));if(on)$('listButton').setAttribute('aria-expanded','true')}
$('listButton').onclick=()=>root.classList.contains('listOpen')?closeList():focusList();
$('pin').onclick=()=>pin();
$('edge').onpointerenter=e=>{if(!e.buttons)wake=setTimeout(openList,150)};
$('edge').onpointerleave=()=>clearTimeout(wake);
$('chapters').onpointerleave=e=>{if(!e.buttons&&$('popup').hidden&&!$('chapters').contains(document.activeElement))closeList()};

// Menus
let anchor=null,barIndex=-1;
function popup(items,from,title,bar=-1){
 const p=$('popup');anchor=from;barIndex=bar;p.setAttribute('aria-label',title);
 p.replaceChildren(...items.map(it=>{
  if(!it)return el('hr');
  const b=button('','',()=>{if(it.off)return;closePopup();it.run();if([document.body,from].includes(document.activeElement)||!document.activeElement)backToPage()});
  b.setAttribute('role',it.on===undefined?'menuitem':it.radio?'menuitemradio':'menuitemcheckbox');
  if(it.on!==undefined)b.setAttribute('aria-checked',String(it.on));if(it.off)b.setAttribute('aria-disabled','true');
  b.append(el('span','',(it.on?'✓ ':'')+it.label),el('kbd','',it.key||''));return b
 }));
 p.hidden=false;const r=from.getBoundingClientRect();
 p.style.left=Math.max(6,Math.min(bar<0?r.left+40:r.left,innerWidth-p.offsetWidth-6))+'px';
 p.style.top=Math.max(6,Math.min(r.bottom,innerHeight-p.offsetHeight-6))+'px';p.querySelector('button').focus()
}
function closePopup(back){$('popup').hidden=true;if(back)anchor?.focus()}
const kindMenu=(at,from)=>popup(KINDS.map(([k,l])=>({label:l,off:k==='contents'&&book.some(c=>c.kind===k),run:()=>insert(at,k)})),from,'Add to book');
$('popup').onkeydown=e=>{
 const all=[...$('popup').querySelectorAll('button')],i=all.indexOf(document.activeElement);
 const to={ArrowDown:(i+1)%all.length,ArrowUp:(i-1+all.length)%all.length,Home:0,End:all.length-1}[e.key];
 if(to!==undefined)all[to].focus();
 else if(e.key==='Escape'||e.key==='Tab')closePopup(true);
 else if(barIndex>=0&&(e.key==='ArrowRight'||e.key==='ArrowLeft'))openMenu(barIndex+(e.key==='ArrowRight'?1:-1));
 else return;
 e.preventDefault();e.stopPropagation()
};
document.addEventListener('pointerdown',e=>{if(!$('popup').hidden&&!$('popup').contains(e.target)&&!e.target.closest('#menubar'))closePopup()});
let zoom=1;
function size(to){zoom=Math.min(1.6,Math.max(.7,to));const s=document.documentElement.style;s.setProperty('--en',21*zoom+'px');s.setProperty('--ml',28*zoom+'px')}
function show(t){tab=t;const c=owner(selected);if(t==='outline'&&!isStory(c))selected=book.find(isStory).id;lastPoint=null;render();backToPage()}
const night=on=>root.classList.toggle('night',on);
function shortcuts(){
 const d=$('dialog'),list=el('dl');
 for(const [k,v] of [['F6','Move between the page, chapters, book views and menus'],['Shift+F6','Move back'],['Escape','Show the controls, or return to the page'],['Alt+Up / Alt+Down','Move the selected chapter in the chapter list'],['Ctrl+Z / Ctrl+Y','Undo / Redo'],['Ctrl+S','Save']])list.append(el('dt','',k),el('dd','',v));
 const row=el('div','actions');row.append(el('span'),button('Close','primary',()=>d.close()));
 d.replaceChildren(el('h2','','Keyboard shortcuts'),list,row);d.onclose=backToPage;d.showModal()
}
const MENUS=[
 ['File',()=>[{label:'Bookshelf',run:()=>location.href='index.html#shelf'},null,{label:'Save',key:'Ctrl+S',run:save},{label:'Save as…',key:'Ctrl+Shift+S',run:saveAs}]],
 ['Edit',()=>[{label:'Undo',key:'Ctrl+Z',off:!past.length,run:undo},{label:'Redo',key:'Ctrl+Y',off:!future.length,run:redo},null,{label:'Move chapter up',off:book.indexOf(owner(selected))<1,run:()=>move(selected,-1)},{label:'Move chapter down',off:book.indexOf(owner(selected))===book.length-1,run:()=>move(selected,1)}]],
 ['Format',()=>[{label:'Larger text',run:()=>size(zoom+.1)},{label:'Smaller text',run:()=>size(zoom-.1)},{label:'Reset text size',run:()=>size(1)},null,{label:'Drop caps',on:root.classList.contains('cap'),run:()=>root.classList.toggle('cap')}]],
 ['View',()=>[{label:'Manuscript',radio:1,on:tab==='manuscript',run:()=>show('manuscript')},{label:'Outline',radio:1,on:tab==='outline',run:()=>show('outline')},null,{label:'Chapters',run:focusList},{label:'Keep chapters open',on:root.classList.contains('pinned'),run:()=>pin()},null,{label:'Page: Paper',radio:1,on:!root.classList.contains('night'),run:()=>night(false)},{label:'Page: Night',radio:1,on:root.classList.contains('night'),run:()=>night(true)}]],
 ['Window',()=>[{label:'Full screen',on:!!document.fullscreenElement,run:()=>document.fullscreenElement?document.exitFullscreen():document.documentElement.requestFullscreen().catch(()=>toast('Full screen is not available here.'))}]],
 ['Help',()=>[{label:'Keyboard shortcuts',run:shortcuts}]]
];
function openMenu(i){i=(i+MENUS.length)%MENUS.length;popup(MENUS[i][1](),$('menubar').children[i],MENUS[i][0],i)}
MENUS.forEach(([title],i)=>{
 const b=button(title,'',()=>openMenu(i));b.setAttribute('role','menuitem');b.setAttribute('aria-haspopup','menu');
 b.onkeydown=e=>{if(e.key==='ArrowDown'){e.preventDefault();openMenu(i)}else if(e.key==='ArrowRight'||e.key==='ArrowLeft')$('menubar').children[(i+(e.key==='ArrowRight'?1:5))%6].focus()};
 $('menubar').append(b)
});
for(const t of ['Manuscript','Notes','Outline','Darlings']){
 const b=button(t,'',()=>show(t.toLowerCase()));if(t==='Notes'||t==='Darlings'){b.disabled=true;b.title='Part of the next walkthrough'}
 $('tabs').append(b)
}
$('retry').onclick=retry;$('saveAs').onclick=saveAs;

// Keys. While text is being composed, every key belongs to the input method.
function region(step){
 const a=document.activeElement,at=a.closest('#chapters')?1:a.closest('footer')?2:a.closest('#top')?3:0,to=(at+step+4)%4;
 reveal();[backToPage,focusList,()=>$('tabs').querySelector('[aria-current]').focus(),()=>$('menubar').firstChild.focus()][to]()
}
document.addEventListener('keydown',e=>{
 if(e.isComposing||e.keyCode===229||$('dialog').open)return;
 const k=e.key.toLowerCase(),mod=e.ctrlKey||e.metaKey;
 if(mod&&k==='z'){e.preventDefault();e.shiftKey?redo():undo()}
 else if(mod&&k==='y'){e.preventDefault();redo()}
 else if(mod&&k==='s'){e.preventDefault();e.shiftKey?saveAs():save()}
 else if(e.key==='F6'){e.preventDefault();region(e.shiftKey?-1:1)}
 else if(e.key==='Escape'){reveal();if(!fieldOf(document.activeElement)){closeList();backToPage()}}
 else{
  const f=fieldOf(e.target);if(!f)return;
  if(tab==='outline')outlineKey(e,f);
  else if(e.key==='Enter'&&f.dataset.key.endsWith(':title')){e.preventDefault();const id=f.dataset.key.split(':')[0];setPoint({key:id+':text',a:[0,0],b:[0,0]})}
 }
});

// Routes
addEventListener('hashchange',()=>location.reload());
addEventListener('load',()=>{
 const h=location.hash;root.classList.add('cap');saveState('✓ Saved');
 if(h==='#outline')tab='outline';if(h==='#night'||h==='#night-quiet')night(true);
 render();backToPage();
 if(h==='#chapters'){pin(true);focusList()}
 if(h==='#save-error')save();
 if(['#save-error','#quiet','#night-quiet'].includes(h))root.classList.add('quiet')
});
