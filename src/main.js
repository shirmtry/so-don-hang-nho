const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const store = {
  get(k, d) { try { const v = JSON.parse(localStorage.getItem('tool:' + k)); return v === null || v === undefined ? d : v; } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem('tool:' + k, JSON.stringify(v)); } catch (e) {} }
};
const fmt = (n, d = 0) => Number(n || 0).toLocaleString('vi-VN', { maximumFractionDigits: d });
const vnd = (n) => fmt(Math.round(Number(n) || 0)) + '₫';
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
let __toastTimer;
function toast(msg) {
  const t = $('#toast'); if (!t) return;
  t.textContent = msg; t.classList.add('show');
  clearTimeout(__toastTimer); __toastTimer = setTimeout(() => t.classList.remove('show'), 2200);
}
function download(name, content, type = 'text/plain') {
  const b = content instanceof Blob ? content : new Blob([content], { type: type + ';charset=utf-8' });
  const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1500);
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); toast('Đã copy!'); }
  catch (e) { toast('Không copy tự động được — hãy bôi đen và copy thủ công'); }
}

// ---------- logic của tool ----------
const STATUS = ['Mới', 'Đang đóng', 'Đã gửi', 'Đã nhận', 'Đã hủy'];
let orders = store.get('orders', []);
function render() {
  const f = $('#filter').value;
  $('#s-count').textContent = orders.length;
  $('#s-open').textContent = orders.filter((o) => o.status === 'Mới' || o.status === 'Đang đóng' || o.status === 'Đã gửi').length;
  $('#s-rev').textContent = vnd(orders.filter((o) => o.status !== 'Đã hủy').reduce((s, o) => s + (Number(o.price) || 0), 0));
  const view = orders.filter((o) => f === 'all' || o.status === f).slice().reverse();
  if (!view.length) { $('#list').innerHTML = '<div class="empty">' + (orders.length ? 'Không có đơn nào ở trạng thái này.' : 'Chưa có đơn nào — thêm đơn đầu tiên ở trên nhé!') + '</div>'; return; }
  $('#list').innerHTML = '<ul class="list">' + view.map((o) => {
    const done = o.status === 'Đã nhận' || o.status === 'Đã hủy';
    return '<li class="list-item ' + (done ? 'done' : '') + '" style="flex-wrap:wrap">' +
      '<div style="flex:1;min-width:180px"><b>' + esc(o.customer) + '</b> · ' + esc(o.item) + '<div class="muted">' + vnd(o.price) + (o.note ? ' · ' + esc(o.note) : '') + ' · ' + esc(o.date) + '</div></div>' +
      '<div class="row" style="gap:6px"><select data-id="' + o.id + '" class="st" style="width:auto;padding:6px 8px;font-size:13px">' +
      STATUS.map((s) => '<option' + (s === o.status ? ' selected' : '') + '>' + s + '</option>').join('') +
      '</select><button class="btn sm danger" data-del="' + o.id + '">✕</button></div></li>';
  }).join('') + '</ul>';
}
$('#btn-add').addEventListener('click', () => {
  const customer = $('#customer').value.trim();
  if (!customer) { toast('Nhập tên khách trước đã'); return; }
  orders.push({ id: Date.now(), customer: customer, item: $('#item').value.trim() || 'Sản phẩm', price: Math.max(0, Number($('#price').value) || 0), note: $('#note').value.trim(), status: 'Mới', date: new Date().toLocaleDateString('vi-VN') });
  store.set('orders', orders);
  ['customer', 'item', 'note'].forEach((id) => { $('#' + id).value = ''; });
  $('#price').value = 0;
  render(); toast('Đã thêm đơn');
});
$('#filter').addEventListener('change', render);
$('#list').addEventListener('change', (e) => {
  const sel = e.target.closest('select[data-id]');
  if (!sel) return;
  const o = orders.find((x) => String(x.id) === sel.dataset.id);
  if (o) { o.status = sel.value; store.set('orders', orders); render(); toast('Đã cập nhật: ' + o.status); }
});
$('#list').addEventListener('click', (e) => {
  const b = e.target.closest('[data-del]');
  if (!b) return;
  orders = orders.filter((o) => String(o.id) !== b.dataset.del);
  store.set('orders', orders); render(); toast('Đã xóa đơn');
});
render();
