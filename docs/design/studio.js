// T2 and T3 walkthroughs: studio, chapters, Outline, Notes, Darlings and Snapshots. Options is in options.js and Goals in goals.js. Fictional data, held in this tab only.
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
let selected=book[3].id,tab='manuscript',lastPoint=null,crossing=false;
let notes={},notePage='book',darlings=[],snaps=[],shown=null;
const places={},view=()=>tab==='notes'?'notes:'+notePage:tab;
function leaveView(){places[view()]=lastPoint;typing=null}

function el(tag,cls='',text){const n=document.createElement(tag);if(cls)n.className=cls;if(text!==undefined)n.textContent=text;return n}
function button(label,cls,fn){const b=el('button',cls,label);b.type='button';b.onclick=fn;return b}
const isStory=c=>STORY.includes(c.kind);
const find=id=>{if(id?.startsWith('note-'))return notes[id.slice(5)];for(const c of book){if(c.id===id)return c;const s=c.sections.find(s=>s.id===id);if(s)return s}};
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
  f.dataset.empty=hint;if(!item.text)f.dataset.hint=hint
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
 const base=para<0?f:f.childNodes[para]||f;if(base.nodeType===3)return [base,Math.min(offset,base.length)];
 const walk=document.createTreeWalker(base,NodeFilter.SHOW_TEXT);let n,last=null;
 while(n=walk.nextNode()){last=n;if(offset<=n.length)return [n,offset];offset-=n.length}
 return last?[last,last.length]:[base,0]
}
function setPoint(point){
 const f=point&&document.querySelector('#'+tab+' [data-key="'+point.key+'"]');if(!f)return false;
 if(tab!=='notes')selected=point.key.split(':')[0];showSelected();
 f.focus({preventScroll:true});getSelection().setBaseAndExtent(...place(f,point.a),...place(f,point.b));
 f.closest('.entry,.line').scrollIntoView({block:'nearest'});lastPoint=point;return true
}
const endOf=(id,prop)=>{const v=find(id)[prop],lines=v.split('\n');const at=prop==='text'?[lines.length-1,lines.at(-1).length]:[-1,v.length];return {key:id+':'+prop,a:at,b:at}};
function backToPage(){
 if(setPoint(lastPoint))return;
 if(tab==='darlings')return $('darlings').focus({preventScroll:true});
 if(tab==='notes')return setPoint(endOf('note-'+notePage,'text'));
 const c=owner(selected)||book.find(isStory);
 if(tab==='outline')return setPoint(endOf((isStory(c)?c:book.find(isStory)).id,'note'));
 setPoint(endOf((c.kind==='contents'?book.find(isStory):c).id,'text'))
}

// One history for typing and structure. Typing in one field is a single step.
// Each notes page has its own history. The story, Outline and Darlings share one.
let typing=null;const steps={},H=()=>steps[tab==='notes'?view():'story']??={past:[],future:[]};
const capture=()=>({...(tab==='notes'?{text:noteOf(notePage).text}:{book:structuredClone(book),darlings:[...darlings],selected,tab,tally:Goals.capture()}),point:readPoint()||lastPoint});
function snapshot(){const h=H();h.past.push(capture());h.future=[];typing=null}
function restore(from,to){
 const h=H();if(!h[from].length)return toast('Nothing to '+(from==='past'?'undo':'redo')+'.');
 h[to].push(capture());const s=h[from].pop();typing=null;
 if(tab==='notes')noteOf(notePage).text=s.text;else{({book,darlings,selected,tab}=s);Goals.undo(s.tally);shown=null}
 render();if(!setPoint(s.point))backToPage();changed()
}
const undo=()=>restore('past','future'),redo=()=>restore('future','past');

function render(){
 root.dataset.tab=tab;for(const t of ['manuscript','notes','outline','darlings'])$(t).hidden=tab!==t;
 $('listTitle').textContent=tab==='notes'?'Notes':'Chapters';$('chapters').setAttribute('aria-label',$('listTitle').textContent);
 for(const b of $('tabs').children)b.textContent.toLowerCase()===tab?b.setAttribute('aria-current','page'):b.removeAttribute('aria-current');
 ({manuscript:drawPages,notes:drawNotes,outline:drawOutline,darlings:drawDarlings})[tab]();drawList();drawSnaps();total()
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
 if(tab==='notes')return drawNotesList();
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
 const c=owner(selected),row=tab==='notes'?notePage:c?.id;
 document.querySelectorAll('.row').forEach(r=>r.dataset.id===row?r.setAttribute('aria-current','true'):r.removeAttribute('aria-current'));
 document.querySelectorAll('.line').forEach(l=>l.classList.toggle('selected',l.dataset.id===selected))
}
function storyTotal(){
 const sum={w:0,c:0};
 for(const c of book)if(isStory(c))for(const x of [c,...c.sections]){sum.w+=measureAs(x.text,false);sum.c+=measureAs(x.text,true)}
 return sum
}
function total(){$('count').textContent=amount(storyTotal()[byChars()?'c':'w']);Goals.sync()}
function openEntry(id){
 leaveView();shown=null;selected=id;tab='manuscript';render();const c=find(id);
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
  // Title, summary, writing and notes all move together. The ID stays, so Notes and Darlings still find it.
  snapshot();const s={...section(c.title,c.text,c.note),id:c.id};into.sections.push(s,...c.sections);book.splice(i,1);done(s.id)
 }else if(e.key==='Tab'){
  e.preventDefault();if(j<0)return;
  // Later sections follow, so the book keeps its order.
  snapshot();const rest=c.sections.splice(j).slice(1),n={...entry('chapter',x.title,x.text,x.note,rest),id:x.id};book.splice(i+1,0,n);done(n.id)
 }else if(e.key==='Backspace'&&!x.note.trim()){
  e.preventDefault();
  if(x.text.trim()||x.title.trim()||hasNotes(x.id)||(j<0&&c.sections.length))return toast('This entry still has a title, writing, notes or sections. Nothing was removed.');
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
function save(){clearTimeout(saving);if(failures){failures--;saveState('! Not saved',true);return false}saveState('✓ Saved');Journey.keep();return true}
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
 d.className='';d.replaceChildren(el('h2','','Save as'),form);d.onclose=backToPage;d.showModal();input.select()
}

// Quiet writing
const reveal=()=>root.classList.remove('quiet');
let toastTimer;
function toast(text){$('toast').textContent=text;clearTimeout(toastTimer);toastTimer=setTimeout(()=>$('toast').textContent='',5000)}
document.addEventListener('beforeinput',e=>{
 const f=fieldOf(e.target);if(!f)return;Goals.before(e);
 if(e.inputType==='historyUndo'||e.inputType==='historyRedo'){e.preventDefault();return}
 if(typing!==f.dataset.key){snapshot();typing=f.dataset.key}
});
document.addEventListener('input',e=>{
 const f=fieldOf(e.target);if(!f)return;
 const [id,prop]=f.dataset.key.split(':'),x=find(id);x[prop]=readField(f,prop);Goals.wrote();
 if(prop==='text')x.text.trim()?delete f.dataset.hint:f.dataset.hint=f.dataset.empty;
 if(!x[prop]&&prop!=='text')f.replaceChildren();
 root.classList.add('quiet');drawList();if(prop==='title')drawContents();changed()
});
document.addEventListener('paste',e=>{
 const f=fieldOf(e.target);if(!f)return;e.preventDefault();Goals.before({});snapshot();typing=f.dataset.key;
 const text=e.clipboardData.getData('text/plain');
 Goals.paste(text,()=>document.execCommand('insertText',false,f.dataset.key.endsWith(':text')?text:text.replace(/\s+/g,' ')));typing=null
});
document.addEventListener('pointermove',e=>{if(e.movementX||e.movementY)reveal()});
document.addEventListener('focusin',e=>{
 const f=fieldOf(e.target);
 if(f){const id=f.dataset.key.split(':')[0];if(tab!=='notes'&&find(id)){selected=id;showSelected()}}else if(e.target.closest('.chrome'))reveal();
 if(!e.target.closest('#chapters,#popup,#listButton'))closeList()
});
document.addEventListener('selectionchange',()=>{const p=readPoint(),s=getSelection();if(p){lastPoint=p;crossing=false}else crossing=!s.isCollapsed&&!!fieldOf(s.anchorNode)&&!!fieldOf(s.focusNode);markParagraph()});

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
 const own=p.getBoundingClientRect(),ui=opts.uiZoom;
 p.style.left=Math.max(6,Math.min(bar<0?r.left+40:r.left,innerWidth-own.width-6))/ui+'px';
 p.style.top=Math.max(6,Math.min(r.bottom,innerHeight-own.height-6))/ui+'px';p.querySelector('button').focus()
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
let zoom=1;const base={en:21,ml:28};
function size(to){zoom=Math.min(1.6,Math.max(.7,to));const s=document.documentElement.style;s.setProperty('--en',base.en*zoom+'px');s.setProperty('--ml',base.ml*zoom+'px')}
function show(t){
 const c=owner(selected);leaveView();if(t==='notes'&&tab!=='notes')notePage=isStory(c)&&(featureOn('notesPages')||hasNotes(c.id))?c.id:'book';
 if(t==='darlings')shown=null;tab=t;if(t==='outline'&&!isStory(c))selected=book.find(isStory).id;
 // Return to the caret, unless another chapter was chosen meanwhile.
 const p=places[view()];lastPoint=p&&(t==='notes'||p.key.split(':')[0]===selected)?p:null;crossing=false;render();if(t==='darlings')$('desk').scrollTop=0;backToPage()
}
const night=on=>root.classList.toggle('night',on);
function shortcuts(){
 const d=$('dialog'),list=el('dl');
 for(const [k,v] of [['F6','Move between the page, chapters, book views and menus'],['Shift+F6','Move back'],['Escape','Show the controls, or return to the page'],['Alt+Up / Alt+Down','Move the selected chapter in the chapter list'],['Ctrl+Z / Ctrl+Y','Undo / Redo'],['Ctrl+Shift+D','Move the selected passage to Darlings'],['Ctrl+S','Save and take a snapshot'],['Ctrl+,','Goals']])list.append(el('dt','',k),el('dd','',v));
 const row=el('div','actions');row.append(el('span'),button('Close','primary',()=>d.close()));
 d.className='';d.replaceChildren(el('h2','','Keyboard shortcuts'),list,row);d.onclose=backToPage;d.showModal()
}
const MENUS=[
 ['File',()=>[{label:'Bookshelf',run:()=>{Goals.leave();location.href=document.querySelector('header a').href}},null,{label:'Save and take snapshot',key:'Ctrl+S',run:saveNow},{label:'Save as…',key:'Ctrl+Shift+S',run:saveAs},null,{label:'Goals…',key:'Ctrl+,',run:Goals.open},{label:'Options…',run:openOptions}]],
 ['Edit',()=>[{label:'Undo',key:'Ctrl+Z',off:!H().past.length,run:undo},{label:'Redo',key:'Ctrl+Y',off:!H().future.length,run:redo},null,{label:'Move to Darlings',key:'Ctrl+Shift+D',off:tab!=='manuscript',run:()=>setAside()},null,{label:'Move chapter up',off:book.indexOf(owner(selected))<1,run:()=>move(selected,-1)},{label:'Move chapter down',off:book.indexOf(owner(selected))===book.length-1,run:()=>move(selected,1)}]],
 ['Format',()=>[{label:'Larger text',run:()=>size(zoom+.1)},{label:'Smaller text',run:()=>size(zoom-.1)},{label:'Reset text size',run:()=>size(1)},null,{label:'Drop caps',on:root.classList.contains('cap'),run:()=>root.classList.toggle('cap')}]],
 ['View',()=>[{label:'Manuscript',radio:1,on:tab==='manuscript',run:()=>show('manuscript')},{label:'Notes',radio:1,on:tab==='notes',run:()=>show('notes')},{label:'Outline',radio:1,on:tab==='outline',run:()=>show('outline')},{label:'Darlings',radio:1,on:tab==='darlings',run:()=>show('darlings')},null,{label:'Snapshots',run:()=>{show('darlings');focusSnaps()}},{label:tab==='notes'?'Notes list':'Chapters',run:focusList},{label:'Keep chapters open',on:root.classList.contains('pinned'),run:()=>pin()},null,{label:'Page: Paper',radio:1,on:!root.classList.contains('night'),run:()=>night(false)},{label:'Page: Night',radio:1,on:root.classList.contains('night'),run:()=>night(true)},...(featureOn('focus')?[null,{label:'Focus mode',on:root.classList.contains('focusMode'),run:()=>{root.classList.toggle('focusMode');backToPage();markParagraph()}}]:[])]],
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
 const b=button(t,'',()=>show(t.toLowerCase()));$('tabs').append(b);if(t!=='Darlings')continue;
 // Drop a selected passage here.
 const passageDrag=e=>dragged&&!e.dataTransfer.types.includes('text/x-entry');
 b.ondragover=e=>{if(passageDrag(e)){e.preventDefault();e.dataTransfer.dropEffect='copy';b.classList.add('drop')}};
 b.ondragleave=()=>b.classList.remove('drop');
 b.ondrop=e=>{e.preventDefault();b.classList.remove('drop');if(passageDrag(e))setAside(dragged)}
}
let dragged=null;
document.addEventListener('dragstart',e=>{dragged=tab==='manuscript'&&fieldOf(e.target)?readPoint()||lastPoint:null;if(dragged)reveal()});
document.addEventListener('dragend',()=>dragged=null);
$('retry').onclick=retry;$('saveAs').onclick=saveAs;

// Notes: one page for the book and one for each chapter, each with its own caret and undo.
const noteOf=id=>notes[id]??={id:'note-'+id,text:''};
const hasNotes=id=>!!notes[id]?.text.trim();
const pastName=id=>{for(const s of snaps)for(const c of s.chapters)if(c.id===id)return c.title||kindName[c.kind];return 'Untitled'};
const itemName=id=>{const c=owner(id),x=find(id);return !c?pastName(id):c===x?label(c):label(c)+', '+(x.title||'section')};
function drawNotes(){
 const chapter=notePage!=='book',x=chapter&&find(notePage),box=el('div','entry'),head=el('h1','noteHead');
 if(chapter)box.append(button('‹ The Book','up',()=>openNotes('book')));
 runs(head,chapter?itemName(notePage):'The Book');box.append(head);
 if(x?.note){const p=el('p','summary');p.append(el('b','','Outline'));runs(p,x.note);box.append(p)}
 box.append(field('body',noteOf(notePage),'text',chapter?'Notes for this chapter':'Notes for the whole book',(chapter?itemName(notePage):'The Book')+' notes'));
 $('notes').replaceChildren(box)
}
function drawNotesList(){
 const row=(id,text)=>{
  const r=button('','row',()=>openNotes(id)),b=el('b','',text);r.dataset.id=id;
  if(id===owner(selected)?.id){const dot=el('span','here','●');dot.setAttribute('role','img');dot.setAttribute('aria-label','The chapter you’re writing');dot.title='The chapter you’re writing';b.prepend(dot)}
  r.append(b,el('small','',notes[id]?.text.split('\n').find(Boolean)||'No notes yet'));return r
 };
 const rows=[row('book','The Book')],lost=Object.keys(notes).filter(id=>id!=='book'&&!find(id)&&hasNotes(id));
 for(const c of book){if(isStory(c)&&(featureOn('notesPages')||hasNotes(c.id)||c.id===notePage))rows.push(row(c.id,label(c)));for(const s of c.sections)if(hasNotes(s.id))rows.push(row(s.id,'Section: '+(s.title||'Untitled')))}
 if(lost.length)rows.push(el('h3','group','No longer in the book'),...lost.map(id=>row(id,pastName(id))));
 $('list').replaceChildren(...rows);showSelected()
}
function openNotes(page){
 leaveView();notePage=page;lastPoint=places[view()]||null;render();backToPage()
}

// Darlings: the passage is saved here before it leaves the page.
let darlingFails=location.hash==='#darling-error'?1:0;
const excerpt=(t,n=64)=>{t=t.replace(/\s+/g,' ').trim();return t.length>n?t.slice(0,n).trimEnd()+'…':t};
const plural=(n,w)=>n+' '+w+(n===1?'':'s');
function toOffset(text,[para,offset]){
 const lines=text.split('\n');let at=0;
 if(para<0){for(const l of lines){if(offset<=l.length)return at+offset;offset-=l.length;at+=l.length+1}return text.length}
 for(let i=0;i<para&&i<lines.length;i++)at+=lines[i].length+1;return Math.min(text.length,at+offset)
}
const toPoint=(text,at)=>{const before=text.slice(0,at).split('\n');return [before.length-1,before.at(-1).length]};
function setAside(point=lastPoint){
 if(tab!=='manuscript')return toast('Darlings come from the manuscript. Select a passage there first.');
 if(crossing)return toast('That selection covers more than one chapter or section. Move one passage at a time.');
 const [id,prop]=(point?.key||':').split(':'),x=find(id);
 if(!x||prop!=='text')return toast('Select a passage first, then press Ctrl+Shift+D.');
 let [from,to]=[toOffset(x.text,point.a),toOffset(x.text,point.b)].sort((a,b)=>a-b);const text=x.text.slice(from,to);
 if(!text.trim())return toast('Select a passage first, then press Ctrl+Shift+D.');
 // A whole paragraph takes its line break along.
 const starts=!from||x.text[from-1]==='\n',ends=to===x.text.length||x.text[to]==='\n';
 if(starts&&ends){if(from)from--;else if(to<x.text.length)to++}
 if(darlingFails){darlingFails--;return toast('Darlings could not be saved, so the passage stayed on your page.')}
 const raw=x.text.slice(from,to);snapshot();
 darlings.unshift({id:'d'+ ++serial,text,raw,origin:id,from:itemName(id),at:new Date(),pre:x.text.slice(Math.max(0,from-60),from),post:x.text.slice(to,to+60)});
 x.text=x.text.slice(0,from)+x.text.slice(to);darlings[0].taken=Goals.take();selected=id;render();
 const p=toPoint(x.text,Math.min(from,x.text.length));setPoint({key:id+':text',a:p,b:p});reveal();changed();
 toast('Moved to Darlings. Ctrl+Z brings it back.')
}
function allAt(text,part){const out=[];for(let i=part?text.indexOf(part):-1;i>=0;i=text.indexOf(part,i+1))out.push(i);return out}
// Only one exact match counts as certain. Anything less is offered as a choice.
function matches(d){
 const x=find(d.origin);if(!x)return {why:'Its chapter is no longer in the book.',at:[]};
 if(!d.pre&&!d.post)return x.text?{why:'Its chapter has new writing.',at:[]}:{sure:0,at:[0]};
 const full=allAt(x.text,d.pre+d.post).map(i=>i+d.pre.length);
 if(full.length===1)return {sure:full[0],at:full};
 if(full.length)return {why:'The wording around it appears more than once.',at:full};
 return {why:'The wording around it has changed.',at:[...new Set([...allAt(x.text,d.pre).map(i=>i+d.pre.length),...allAt(x.text,d.post)])]}
}
function putBack(d,id,at,raw){
 // The chapter is saved with the passage in it before Darlings lets it go.
 if(!save())return toast('The chapter could not be saved, so the passage stayed in Darlings.');
 leaveView();tab='manuscript';shown=null;selected=id;lastPoint=null;snapshot();
 const x=find(id);x.text=x.text.slice(0,at)+raw+x.text.slice(at);Goals.putBack(d.taken);darlings=darlings.filter(o=>o!==d);
 render();const lead=raw.startsWith('\n')?1:0,tail=raw.length>1&&raw.endsWith('\n')?1:0;
 setPoint({key:id+':text',a:toPoint(x.text,at+lead),b:toPoint(x.text,at+raw.length-tail)});changed();
 toast('Restored to '+itemName(id)+'. Ctrl+Z undoes it.')
}
function restoreDarling(d){const m=matches(d);m.sure===undefined?choosePlace(d,m):putBack(d,d.origin,m.sure,d.raw)}
function ask(title,...body){
 const d=$('dialog');d.onclose=null;d.className='wide';d.replaceChildren(el('h2','',title),...body);
 const h=d.firstChild;h.id='dialogTitle';d.setAttribute('aria-labelledby','dialogTitle');d.showModal();return d
}
const passage=(cls,text)=>{const p=el('blockquote',cls);text.split('\n').forEach((l,i)=>{if(i)p.append(el('br'));runs(p,l)});return p};
function choosePlace(d,m){
 const chapter=el('select'),where=el('select'),preview=el('div','preview'),row=el('div','actions');let options=[];
 const targets=book.filter(isStory).flatMap(c=>[c,...c.sections]);
 for(const x of targets){const o=el('option','',itemName(x.id));o.value=x.id;chapter.append(o)}
 if(targets.some(x=>x.id===d.origin))chapter.value=d.origin;
 const fill=()=>{
  const x=find(chapter.value),lines=x.text?x.text.split('\n'):[];options=[];
  if(x.id===d.origin)m.at.forEach((at,i)=>options.push({at,raw:d.raw,text:'Matching wording'+(m.at.length>1?', '+(i+1)+' of '+m.at.length:'')}));
  options.push({at:0,raw:lines.length?d.text+'\n':d.text,text:'At the beginning'});
  let at=0;lines.forEach((l,i)=>{at+=l.length;options.push({at,raw:'\n'+d.text,text:i===lines.length-1?'At the end':'After “'+excerpt(l,34)+'”'});at++});
  where.replaceChildren(...options.map((o,i)=>{const n=el('option','',o.text);n.value=i;return n}));
  where.value=x.id===d.origin&&m.at.length?0:options.length-1;draw()
 };
 const draw=()=>{
  const x=find(chapter.value),o=options[where.value],before=x.text.slice(0,o.at),after=x.text.slice(o.at),p=el('p');
  const near=before.slice(-90),far=after.slice(0,90);
  const add=(n,t)=>t.split('\n').forEach((l,i)=>{if(i)n.append(el('br'));runs(n,l)});
  add(p,(before.length>90?'…':'')+near);const mark=el('mark');add(mark,o.raw);p.append(mark);add(p,far+(after.length>90?'…':''));
  preview.replaceChildren(el('small','','Where it will go'),p)
 };
 chapter.onchange=fill;where.onchange=draw;fill();
 const pair=el('div','pair');for(const [t,s] of [['Chapter',chapter],['Place',where]]){const l=el('label','',t);l.append(s);pair.append(l)}
 const ok=button('Place here','primary',()=>{const o=options[where.value],id=chapter.value;dlg.close();putBack(d,id,o.at,o.raw)});
 row.append(button('Cancel','',()=>dlg.close()),ok);
 const dlg=ask('Where should this go?',el('p','why',m.why),pair,preview,row);chapter.focus()
}
function deleteDarling(d){
 const row=el('div','actions');
 row.append(button('Cancel','',()=>dlg.close()),button('Delete forever','danger',()=>{
  dlg.close();snapshot();darlings=darlings.filter(o=>o!==d);render();changed();backToPage();toast('Deleted. Ctrl+Z brings it back.')
 }));
 const dlg=ask('Delete this Darling forever?',passage('',excerpt(d.text,220)),row);row.firstChild.focus()
}
function drawDarlings(){
 const page=$('darlings');if(shown)return drawSnapshot(page);
 const cards=darlings.map(d=>{
  const c=el('section','darling'),meta=el('div','meta'),info=el('span');
  runs(info,'From '+d.from+' · '+d.at.toLocaleDateString('en-US',{month:'short',day:'numeric'})+' · '+amount(measure(d.text)));
  const back=button('Restore','',()=>restoreDarling(d)),gone=button('Delete forever','',()=>deleteDarling(d));
  back.setAttribute('aria-label','Restore “'+excerpt(d.text,40)+'”');gone.setAttribute('aria-label','Delete “'+excerpt(d.text,40)+'” forever');
  const acts=el('span');acts.append(back,gone);meta.append(info,acts);c.append(passage('',d.text),meta);return c
 });
 if(!cards.length)cards.push(el('p','empty','When a passage you love no longer fits, select it and drag it to the Darlings tab, or press Ctrl+Shift+D. It leaves the page and waits here.'));
 page.replaceChildren(el('h1','noteHead','Darlings'),...cards)
}

// Snapshots: newest first. Undo never removes one.
let snapFails=location.hash.startsWith('#restore-error')?1:0;
const sig=c=>JSON.stringify([c.kind,c.title,c.text,c.sections.map(s=>[s.id,s.title,s.text])]);
const shape=list=>JSON.stringify([list.map(c=>[c.id,sig(c)])]);
const differing=(a,b)=>a.filter(c=>{const o=b.find(x=>x.id===c.id);return !o||sig(o)!==sig(c)});
const time=d=>d.toLocaleTimeString('en-US',{hour:'numeric',minute:'2-digit'});
const dayOf=d=>{const y=new Date();if(d.toDateString()===y.toDateString())return 'Today';y.setDate(y.getDate()-1);return d.toDateString()===y.toDateString()?'Yesterday':'Earlier'};
const dateOf=d=>d.toLocaleDateString('en-US',{month:'short',day:'numeric'});
const when=d=>dayOf(d)==='Earlier'?dateOf(d)+' at '+time(d):dayOf(d).toLowerCase()+' at '+time(d);
function takeSnapshot(why){
 if(snapFails){snapFails--;return {failed:true}}
 const last=snaps[0];
 if(last&&JSON.stringify(last.chapters)===JSON.stringify(book))return {same:true};
 snaps.unshift({id:'p'+ ++serial,at:new Date(),why,chapters:structuredClone(book)});drawSnaps();
 return {changed:last?differing(book,last.chapters).length:book.length}
}
function saveNow(){
 if(!save())return toast('Not saved, so no snapshot was taken. Your writing is safe in this window.');
 const r=takeSnapshot('Taken by you');
 toast(r.failed?'Saved. The snapshot could not be taken.':r.same?'Saved. Nothing has changed since your last snapshot.':'Saved. Snapshot taken: '+plural(r.changed,'chapter')+' changed.')
}
function drawSnaps(){
 let group='';const rows=[];
 snaps.forEach((s,i)=>{
  if(dayOf(s.at)!==group)rows.push(el('h3','group',group=dayOf(s.at)));
  const n=i<snaps.length-1?differing(s.chapters,snaps[i+1].chapters).length:-1;
  const r=button('','snap',()=>openSnapshot(s));r.dataset.id=s.id;
  if(shown===s)r.setAttribute('aria-current','true');
  r.append(el('b','',(group==='Earlier'?dateOf(s.at)+', ':'')+time(s.at)),el('small','',s.why),el('small','',n<0?'The whole book':n?plural(n,'chapter')+' changed':'No chapters changed'));rows.push(r)
 });
 if(!rows.length)rows.push(el('p','empty','Press Ctrl+S to save and take a snapshot.'));
 $('snapList').replaceChildren(...rows)
}
function focusSnaps(){reveal();($('snapList').querySelector('[aria-current]')||$('snapList').querySelector('button')||$('snaps')).focus()}
// Words of `old` that the current text no longer has, found by longest common run.
function goneWords(old,now){
 const a=old.split(/(\s+)/),b=now.split(/\s+/).filter(Boolean),w=a.map((t,i)=>i).filter(i=>a[i].trim());
 const t=Array.from({length:w.length+1},()=>new Uint16Array(b.length+1));
 for(let i=w.length-1;i>=0;i--)for(let j=b.length-1;j>=0;j--)t[i][j]=a[w[i]]===b[j]?t[i+1][j+1]+1:Math.max(t[i+1][j],t[i][j+1]);
 const gone=new Set();let i=0,j=0;
 while(i<w.length){if(j<b.length&&a[w[i]]===b[j]){i++;j++}else if(j<b.length&&t[i][j+1]>=t[i+1][j])j++;else gone.add(w[i++])}
 const out=[];a.forEach((s,k)=>{const g=gone.has(k)||(!s.trim()&&!s.includes('\n')&&gone.has(k-1)&&gone.has(k+1)),l=out.at(-1);l&&l.gone===g?l.text+=s:out.push({gone:g,text:s})});return out
}
function oldText(x){
 const box=el('div','body'),now=find(x.id)?.text||'';let p=el('p');box.append(p);
 for(const part of goneWords(x.text,now))part.text.split('\n').forEach((line,i)=>{
  if(i){p=el('p');box.append(p)}if(!line)return;
  if(part.gone){const m=el('mark','gone');runs(m,line);p.append(m)}else runs(p,line)
 });
 return box
}
// Chapter names as they were, numbered within the snapshot.
function oldLabel(s,c){const now=book;book=s.chapters;const l=label(c);book=now;return l}
function plan(s,one){
 // Works on a copy. Returns the new book and what the writer should know first.
 const next=structuredClone(book),summary=new Map(next.flatMap(c=>[c,...c.sections]).map(x=>[x.id,x.note]));
 const build=c=>{const n=structuredClone(c);for(const x of [n,...n.sections])if(summary.has(x.id))x.note=summary.get(x.id);return n};
 const chosen=one?[one]:s.chapters,built=chosen.map(build),ids=new Set(built.flatMap(c=>[c.id,...c.sections.map(x=>x.id)]));let result;const emptied=[],kept=[],has=(list,id)=>list.some(c=>c.id===id||c.sections.some(x=>x.id===id));
 const keepSummaries=(old,fresh)=>{for(const x of old.sections)if(!ids.has(x.id)){
  // One chapter keeps what was added to it. The whole book goes back, except for summaries.
  if(one){kept.push(x.title||x.note||'Untitled section');fresh.sections.push(x);continue}
  if(x.text.trim())emptied.push(x.title||'Untitled section');if(x.note.trim()||x.title.trim())fresh.sections.push({...x,text:''})}};
 if(!one){for(const c of next){const f=built.find(b=>b.id===c.id);if(f)keepSummaries(c,f)}result=built}
 else{
  const fresh=built[0],old=next.find(c=>c.id===one.id);if(old)keepSummaries(old,fresh);
  for(const c of next)if(c!==old){
   if(ids.has(c.id)){const more=c.sections.filter(x=>!ids.has(x.id));fresh.sections.push(...more);kept.push(...more.map(x=>x.title||x.note||'Untitled section'))}
   else c.sections=c.sections.filter(x=>!ids.has(x.id))
  }
  result=next.filter(c=>c===old||!ids.has(c.id));
  if(old)result[result.indexOf(old)]=fresh;
  else{const order=s.chapters.map(c=>c.id),before=order.slice(0,order.indexOf(one.id)).reverse().find(id=>result.some(c=>c.id===id));result.splice(before?result.findIndex(c=>c.id===before)+1:0,0,fresh)}
 }
 const moved=[...ids].filter(id=>has(book,id)&&owner(id).id!==chosen.find(c=>has([c],id)).id).map(id=>find(id).title||find(id).note||'Untitled');
 return {result,emptied,kept,moved,leaving:book.filter(c=>!has(result,c.id)).map(label),returning:chosen.filter(c=>!has(book,c.id)).map(c=>oldLabel(s,c)),changing:chosen.filter(c=>{const n=book.find(x=>x.id===c.id);return n&&sig(n)!==sig(c)}).map(c=>label(book.find(x=>x.id===c.id)))}
}
function restoreSnapshot(s,one){
 const p=plan(s,one),facts=el('ul','facts'),fact=t=>{const li=el('li');runs(li,t);facts.append(li)},list=a=>a.join('; ');
 if(p.changing.length)fact('Goes back to how it was '+when(s.at)+': '+list(p.changing)+'.');
 if(p.returning.length)fact('Returns to the book: '+list(p.returning)+'.');
 if(p.leaving.length)fact('Leaves the book, because it was added later: '+list(p.leaving)+'.');
 if(p.moved.length)fact('Moves back to its place in that version, with its writing from then: '+list(p.moved)+'.');
 if(p.kept.length)fact('Stays in the chapter, because it was added later: '+list(p.kept)+'.');
 if(p.emptied.length)fact('Sections added later lose their writing: '+list(p.emptied)+'.');
 fact('Notes, Outline summaries and Darlings stay as they are.');fact('A snapshot of the book as it is now is taken first.');
 const first=(one?[one]:s.chapters).find(c=>{const n=book.find(x=>x.id===c.id);return !n||sig(n)!==sig(c)}),now=first&&book.find(x=>x.id===first.id);
 const body=[facts];
 if(now&&now.text!==first.text){
  const a=now.text.split('\n'),b=first.text.split('\n'),i=Math.max(0,a.findIndex((l,k)=>l!==b[k])),box=el('div','compare');
  for(const [t,l] of [['On your page now',a[i]],['After restoring',b[i]]]){const c=el('div');c.append(el('small','',t),passage('',excerpt(l||'(nothing here)',170)));box.append(c)}
  body.push(box)
 }
 const alert=el('p','alert'),row=el('div','actions');alert.setAttribute('role','alert');
 const go=button('Restore','primary',()=>{
  if(takeSnapshot('Before a restore').failed){alert.textContent='The safety snapshot could not be taken. Nothing was changed.';go.textContent='Retry';return}
  dlg.close();leaveView();tab='manuscript';shown=null;lastPoint=null;if(!find(selected))selected=book.find(isStory).id;snapshot();
  book=p.result;selected=one?one.id:first?.id||selected;if(!find(selected))selected=book.find(isStory).id;
  render();const c=owner(selected);setPoint({key:c.id+(c.kind==='contents'?':x':':text'),a:[0,0],b:[0,0]})||backToPage();changed();
  toast('Restored from '+when(s.at)+'. Ctrl+Z undoes it.')
 });
 row.append(button('Cancel','',()=>dlg.close()),go);
 const dlg=ask(one?'Restore this chapter?':'Restore the whole book?',...body,alert,row);row.firstChild.focus()
}
function drawSnapshot(page){
 const s=shown,diff=differing(s.chapters,book),added=book.filter(c=>!s.chapters.some(x=>x.id===c.id)).length;
 const band=el('div','band'),text=el('div'),acts=el('div','snapActs'),all=button('Restore Whole Book','',()=>restoreSnapshot(s));
 all.disabled=shape(s.chapters)===shape(book);
 text.append(el('h1','noteHead','Your book, '+when(s.at)),el('p','',(diff.length?plural(diff.length,'chapter')+(diff.length===1?' differs':' differ')+' from now':'Every chapter is the same as now')+(added?' · '+plural(added,'chapter')+' added since':'')+'. Read only.'));
 if(diff.length){const k=el('p');k.append(el('mark','gone','Underlined words'),' are no longer in your book.');text.append(k)}
 acts.append(button('Back to Darlings','',closeSnapshot),all,el('span','','As it was '+when(s.at)));band.append(text);
 page.replaceChildren(band,acts,...s.chapters.map(c=>{
  const now=book.find(x=>x.id===c.id),differs=diff.includes(c),e=el('section','old'+(differs?' differs':'')),h=el('div','oldHead'),t=el('h2'),l=oldLabel(s,c);runs(t,l);
  h.append(t,el('span','tag',!differs?'Same as now':now?'Differs from now':find(c.id)?'Now a section':'No longer in the book'));
  if(differs){const b=button('Restore This Chapter','',()=>restoreSnapshot(s,c));b.setAttribute('aria-label','Restore This Chapter: '+l);h.append(b)}
  e.append(h);if(c.kind==='contents')e.append(el('p','ghost','Built from your chapters'));else if(c.text)e.append(oldText(c));
  for(const x of c.sections){e.append(el('div','break','***'));if(x.title)e.append(el('p','ghost',x.title));if(x.text)e.append(oldText(x))}
  return e
 }))
}
function openSnapshot(s){
 shown=s;render();$('darlings').focus({preventScroll:true});($('darlings').querySelector('.differs')||$('darlings').firstChild).scrollIntoView({block:'start'})
}
function closeSnapshot(){const id=shown?.id;shown=null;render();$('desk').scrollTop=0;($('snapList').querySelector('[data-id="'+id+'"]')||$('darlings')).focus()}

// Fixtures for this walkthrough
function sampleData(h){
 const ago=(days,hour,min)=>{const d=new Date();d.setDate(d.getDate()-days);d.setHours(hour,min,0,0);return d};
 const old=text=>{const b=structuredClone(book);b.find(c=>c.id==='e4').text=text;return b},letter=find('e4').text;
 const ferryman=entry('chapter','The Ferryman','He had carried her father across once, and never said so.\nThe rope was older than both of them.');
 if(h!=='#darlings-empty')darlings=[
  {id:'d1',text:'The river kept its own hours and told no one.',raw:'\nThe river kept its own hours and told no one.',origin:'e4',from:'1 · The Letter',at:ago(1,20,15),pre:letter.split('\n')[0].slice(-60),post:letter.slice(letter.indexOf('\n'),letter.indexOf('\n')+60)},
  {id:'d2',text:'“പുഴയ്ക്ക് എല്ലാം അറിയാം,” he said, and would not say what.',raw:'\n“പുഴയ്ക്ക് എല്ലാം അറിയാം,” he said, and would not say what.',origin:ferryman.id,from:'3 · The Ferryman',at:ago(3,18,40),pre:'and never said so.',post:'\nThe rope was older'}
 ];
 if(h==='#origin-gone'){
  find('e9').text='The lamp was lit. She knocked twice.\nNobody came.\nThe lamp was lit. She knocked twice.';
  darlings.push({id:'d3',text:'The paint had gone the color of rain. ',raw:'The paint had gone the color of rain. ',origin:'e9',from:'4 · The House on the Hill',at:ago(4,9,5),pre:'The lamp was lit. ',post:'She knocked twice.'})
 }
 const a=old(letter.split('\n')[0]+'\nMeera did not open the envelope. She knew the hand, and the hand had been still for eleven years.');
 a.splice(5,0,structuredClone(ferryman));a.splice(a.findIndex(c=>c.id==='e8'),1);a.splice(a.findIndex(c=>c.id==='e9'),1);
 const b=old(letter.replace('Her father had written just one line on the back.','Her father had written one careful line across the back, in the blue ink he saved for bad news.'));
 b.splice(5,0,structuredClone(ferryman));b.splice(b.findIndex(c=>c.id==='e9'),1);
 const c=old(letter.replace('She read it twice.','She read it twice, then once more by the window.'));
 snaps=[{id:'p1',at:new Date(Math.max(ago(0,0,1),Date.now()-54e5)),why:'Start of the day',chapters:c},{id:'p2',at:ago(1,21,40),why:'Taken by you',chapters:b},{id:'p3',at:ago(5,8,12),why:'Start of the day',chapters:a}];
 notes={book:{id:'note-book',text:'The ferry stops running in monsoon. Check the year of the last crossing.\nMeera never learned to swim.'},e4:{id:'note-e4',text:'The envelope is blue. Keep it dry until Chapter 3.\nഅച്ഛന്റെ കൈയക്ഷരം ചെരിഞ്ഞതാണ്.'},[ferryman.id]:{id:'note-'+ferryman.id,text:'He never gives his name.'}}
}

// Keys. While text is being composed, every key belongs to the input method.
function region(step){
 const a=document.activeElement,stops=[['main',backToPage],['#chapters',focusList],...(tab==='darlings'?[['#snaps',focusSnaps]]:[]),['footer',()=>$('tabs').querySelector('[aria-current]').focus()],['#top',()=>$('menubar').firstChild.focus()]];
 const at=Math.max(0,stops.findIndex(([s])=>a.closest(s)));reveal();stops[(at+step+stops.length)%stops.length][1]()
}
document.addEventListener('keydown',e=>{
 if(e.isComposing||e.keyCode===229||$('dialog').open||$('options').open||$('goals').open)return;
 const k=e.key.toLowerCase(),mod=e.ctrlKey||e.metaKey;
 if(mod&&k==='z'){e.preventDefault();e.shiftKey?redo():undo()}
 else if(mod&&k==='y'){e.preventDefault();redo()}
 else if(mod&&k==='s'){e.preventDefault();e.shiftKey?saveAs():saveNow()}
 else if(mod&&k===','){e.preventDefault();Goals.open()}
 else if(mod&&e.shiftKey&&k==='d'){e.preventDefault();setAside()}
 else if(e.key==='F6'){e.preventDefault();region(e.shiftKey?-1:1)}
 else if(e.key==='Escape'){reveal();if(shown)return closeSnapshot();if(!fieldOf(document.activeElement)){closeList();backToPage()}}
 else{
  const f=fieldOf(e.target);if(!f)return;
  if(tab==='outline')outlineKey(e,f);
  else if(e.key==='Enter'&&f.dataset.key.endsWith(':title')){e.preventDefault();const id=f.dataset.key.split(':')[0];setPoint({key:id+':text',a:[0,0],b:[0,0]})}
 }
});

// Routes
addEventListener('hashchange',()=>location.reload());
addEventListener('load',()=>{
 // An -ask route opens on the question itself.
 const asks=location.hash.endsWith('-ask'),h=location.hash.replace('-ask','');root.classList.add('cap');saveState('✓ Saved');
 sampleData(h);optionsFixture(h);Goals.fixture(h);Journey.load(h);wireOptions();if(h==='#options-notes'){tab='notes';notePage='e4'}
if(h==='#outline')tab='outline';
 if(h==='#notes'){tab='notes';notePage='e4'}
 if(['#darlings','#darlings-empty','#origin-gone','#snapshots','#restore-error'].includes(h))tab='darlings';
 if(h==='#darling-error')lastPoint={key:'e4:text',a:[1,0],b:[1,find('e4').text.split('\n')[1].length]};
if(h==='#night'||h==='#night-quiet')night(true);
 render();backToPage();
 if(h==='#snapshots')focusSnaps();
 if(h==='#restore-error')openSnapshot(snaps[1]);
 if(asks&&h==='#origin-gone')restoreDarling(darlings[1]);
 if(asks&&h==='#restore-error'){restoreSnapshot(shown);$('dialog').querySelector('.primary').click()}
 if(h==='#chapters'){pin(true);focusList()}
 if(h==='#save-error')save();
 if(h.startsWith('#goals')&&h!=='#goals-sprint')Goals.open();
 if(asks&&h==='#goals'){const i=$('goal-book');i.value='-5';i.dispatchEvent(new Event('input'));$('goalPanel').scrollTop=1e4}
 if(h.startsWith('#options'))openOptions();
 if(h==='#options-mac')$('optPanel').scrollTop=1e4;
 if(asks&&h==='#options-notes')changeCount('chars');
 if(asks&&h==='#options-error')saveOptions();
 if(['#save-error','#quiet','#night-quiet'].includes(h))root.classList.add('quiet')
});
