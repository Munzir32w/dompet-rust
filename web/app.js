const rupiah = value => new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 }).format(value);
const $ = selector => document.querySelector(selector);
$('#today').textContent = new Intl.DateTimeFormat('id-ID', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }).format(new Date());
$('#date').value = new Date().toISOString().slice(0, 10);
$('#kind').addEventListener('change', event => {
  const select = $('#category');
  const options = event.target.value === 'income'
    ? ['Gaji', 'Freelance', 'Investasi', 'Hadiah', 'Lainnya']
    : ['Makanan', 'Transportasi', 'Belanja', 'Tagihan', 'Kesehatan', 'Hiburan', 'Lainnya'];
  const previous = select.value;
  select.replaceChildren(...options.map(item => new Option(item, item)));
  if (options.includes(previous)) select.value = previous;
});
async function api(url, options) {
  const response = await fetch(url, options);
  if (!response.ok) {
    let message = 'Permintaan gagal. Coba lagi.';
    try { message = (await response.json()).error || message; } catch (_) {}
    throw new Error(message);
  }
  return response.status === 204 ? null : response.json();
}
async function refresh() {
  const [transactions, summary] = await Promise.all([api('/api/transactions'), api('/api/summary')]);
  $('#balance').textContent = rupiah(summary.balance);
  $('#income').textContent = rupiah(summary.income);
  $('#expense').textContent = rupiah(summary.expense);
  $('#count').textContent = `${transactions.length} catatan`;
  const list = $('#transactions');
  if (!transactions.length) {
    list.innerHTML = '<div class="empty-state"><span>＋</span>Belum ada transaksi.<br>Tambahkan catatan pertamamu.</div>';
    return;
  }
  list.replaceChildren(...transactions.map(item => {
    const row = document.createElement('article'); row.className = 'transaction';
    const icon = document.createElement('span'); icon.className = `transaction-icon ${item.kind === 'income' ? 'income-icon' : ''}`; icon.textContent = item.kind === 'income' ? '↙' : '↗';
    const info = document.createElement('div'); info.className = 'transaction-info';
    const title = document.createElement('strong'); title.textContent = item.description;
    const detail = document.createElement('span'); detail.textContent = `${item.category} · ${new Intl.DateTimeFormat('id-ID', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' }).format(new Date(`${item.date}T12:00:00Z`))}`;
    info.append(title, detail);
    const amount = document.createElement('span'); amount.className = `transaction-amount ${item.kind}`; amount.textContent = `${item.kind === 'income' ? '+' : '−'} ${rupiah(item.amount)}`;
    const remove = document.createElement('button'); remove.className = 'delete-button'; remove.type = 'button'; remove.textContent = '×'; remove.setAttribute('aria-label', `Hapus ${item.description}`); remove.addEventListener('click', async () => {
      if (!window.confirm(`Hapus transaksi “${item.description}”?`)) return;
      try { await api(`/api/transactions/${item.id}`, { method: 'DELETE' }); await refresh(); }
      catch (error) { alert(error.message); }
    });
    row.append(icon, info, amount, remove); return row;
  }));
}
$('#transaction-form').addEventListener('submit', async event => {
  event.preventDefault(); const form = event.currentTarget; const message = $('#form-message'); message.textContent = '';
  const data = Object.fromEntries(new FormData(form)); data.amount = Number(data.amount);
  try {
    await api('/api/transactions', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(data) });
    form.elements.description.value = ''; form.elements.amount.value = ''; message.style.color = '#176b4b'; message.textContent = 'Transaksi tersimpan.'; await refresh();
  } catch (error) { message.style.color = '#ca6255'; message.textContent = error.message; }
});
refresh().catch(() => { $('#transactions').innerHTML = '<div class="empty-state">Server belum terhubung. Jalankan aplikasi Rust lalu muat ulang.</div>'; $('#form-message').textContent = 'Tidak dapat memuat data.'; });
