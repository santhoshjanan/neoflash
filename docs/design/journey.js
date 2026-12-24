// T6 walkthrough: joins setup, the studio and the Bookshelf into one session for a new writer.
// index.html#new-writer starts clean. index.html#return stands for opening NeoFlash again.
// The book is kept in this browser tab only.
const Journey=(()=>{
 const KEY='neoflash-journey',write=v=>sessionStorage.setItem(KEY,JSON.stringify(v));
 const read=()=>JSON.parse(sessionStorage.getItem(KEY)||'null',(k,v)=>k==='at'&&typeof v==='string'?new Date(v):v);
 let open=false;

 // Studio
 function keep(){
  if(!open)return;
  write({...read(),title:$('bookTitle').textContent,book,notes,notePage,darlings,snaps,tab,selected,serial,point:readPoint()||lastPoint,opts,cap:root.classList.contains('cap'),zoom,goals:Goals.state(),words:storyTotal().w,goal:Goals.set.book})
 }
 function load(h){
  if(h!=='#book')return;const j=read();if(!j)return location.replace('index.html#new-writer');
  if(j.book){({book,notes,notePage,darlings,snaps,tab,selected,serial,opts}=j);lastPoint=j.point}
  else{book=[entry('chapter')];notes={};darlings=[];snaps=[];selected=book[0].id;tab=j.plot?'outline':'manuscript';opts.features={};opts.writingStyle=j.plot?'plotter':'pantser'}
  Goals.load(j.goals);$('bookTitle').textContent=j.title;document.querySelector('header a').href='index.html#my-shelf';
  base.en=j.en;base.ml=j.ml;size(j.zoom||1);root.classList.toggle('cap',j.cap);
  const s=el('style','','.page{font-family:"'+j.latin+'",serif}.page span:lang(ml){font-family:"'+j.indic+'"}');document.head.append(s);
  open=true;addEventListener('pagehide',keep)
 }

 // Setup and Bookshelf
 function begin(b){
  write({title:b.title,plot,author:$('author').value.trim(),pen:$('pen').value.trim(),latin:$('latin').value,indic:$('indic').value,en:+$('en').value,ml:+$('ml').value,cap:$('cap').value!=='None'});
  location.href='studio.html#book'
 }
 function launch(h){
  if(h==='#new-writer'){sessionStorage.removeItem(KEY);return false}
  const j=read();if(!['#return','#my-shelf'].includes(h))return false;
  if(!j){setupDone=false;return false}
  if(h==='#return'){location.replace('studio.html#book');return true}
  $('author').value=j.author;$('pen').value=j.pen;
  const b=draft(j.title,illustrations[0],j.words||0,j.goal||0);b.journey=true;library[0].books=[b];current=b;go('shelf');focusBook(b);
  addEventListener('pagehide',()=>write({...read(),title:b.title}));return true
 }
 return {load,keep,begin,launch}
})();
