/**
 * App — main application logic for Device CRUD page.
 */

// ---- State ----
let currentTab = 'devices';
let currentPage = 1;
let currentPageSize = 10;
let currentTotal = 0;
let currentSearch = '';
let currentVendor = '';
let currentStatus = '';
let editingId = null;

// ---- Init ----
document.addEventListener('DOMContentLoaded', () => {
  loadDevicePage();
});

// ---- Tab Switching ----
function switchTab(name) {
  currentTab = name;

  document.querySelectorAll('.nav-item').forEach(el => {
    el.classList.toggle('active', el.dataset.tab === name);
  });
  document.querySelectorAll('.tab-panel').forEach(el => {
    el.classList.toggle('active', el.id === `tab-${name}`);
  });

  if (name === 'devices')  loadDevicePage();
  if (name === 'health')   loadHealth();
}

// ---- Theme Toggle ----
function toggleTheme() {
  const html = document.documentElement;
  const current = html.getAttribute('data-theme');
  const next = current === 'light' ? 'dark' : 'light';
  html.setAttribute('data-theme', next);
  localStorage.setItem('theme', next);
}

// Apply saved theme on load
(function() {
  const saved = localStorage.getItem('theme');
  if (saved) document.documentElement.setAttribute('data-theme', saved);
})();

// ---- Health ----
async function loadHealth() {
  const el = document.getElementById('health-content');
  try {
    const data = await ApiClient.get('/health');
    el.innerHTML = `<div class="empty-state">
      <h2 style="color:var(--color-success)">&#10003; ${data.data.status || 'ok'}</h2>
      <p>Version: ${data.data.version || '-'}</p>
      <p>Uptime: ${data.data.uptime || '-'}</p>
    </div>`;
  } catch (e) {
    el.innerHTML = `<div class="empty-state"><h2 style="color:var(--color-danger)">Health check failed</h2><p>${e.message}</p></div>`;
  }
}

// ---- Device Page ----
async function loadDevicePage() {
  await Promise.all([loadStats(), loadDevices(), loadVendorFilter()]);
}

async function loadStats() {
  try {
    const data = await ApiClient.get('/devices');
    const items = data.data.items || [];
    const total = items.length;
    const online = items.filter(d => d.status === 'online').length;
    const offline = items.filter(d => d.status === 'offline').length;
    const warning = items.filter(d => d.status === 'warning').length;

    document.getElementById('stats-row').innerHTML = `
      <div class="stat-card"><span class="stat-label">Total</span><span class="stat-value">${total}</span></div>
      <div class="stat-card"><span class="stat-label">Online</span><span class="stat-value" style="color:var(--color-success)">${online}</span></div>
      <div class="stat-card"><span class="stat-label">Offline</span><span class="stat-value" style="color:var(--color-danger)">${offline}</span></div>
      <div class="stat-card"><span class="stat-label">Warning</span><span class="stat-value" style="color:var(--color-warning)">${warning}</span></div>
    `;
  } catch (e) {
    console.error('Stats error:', e);
  }
}

async function loadVendorFilter() {
  try {
    const data = await ApiClient.get('/devices');
    const vendors = [...new Set((data.data.items || []).map(d => d.vendor))].sort();
    const sel = document.getElementById('filter-vendor');
    sel.innerHTML = '<option value="">All Vendors</option>' +
      vendors.map(v => `<option value="${v}">${v}</option>`).join('');
  } catch (e) { /* ignore */ }
}

async function loadDevices() {
  try {
    const params = new URLSearchParams();
    params.set('page', currentPage);
    params.set('page_size', currentPageSize);
    if (currentSearch) params.set('search', currentSearch);
    if (currentVendor) params.set('vendor', currentVendor);
    if (currentStatus) params.set('status', currentStatus);

    const data = await ApiClient.get('/devices?' + params.toString());
    const paged = data.data;
    const items = paged.items || [];
    currentTotal = paged.total || 0;

    const columns = [
      { key: 'id',        label: 'ID' },
      { key: 'name',      label: 'Name' },
      { key: 'ip_address',label: 'IP Address' },
      { key: 'vendor',    label: 'Vendor' },
      { key: 'model',     label: 'Model' },
      { key: 'status',    label: 'Status', render: v => `<span class="badge badge-${v}">${v}</span>` },
    ];

    Table.render('device-table', columns, items, onTableAction);
    renderPagination();
  } catch (e) {
    document.getElementById('device-table').innerHTML =
      `<div class="empty-state"><p>Error: ${e.message}</p></div>`;
  }
}

function renderPagination() {
  const totalPages = Math.ceil(currentTotal / currentPageSize) || 1;
  const el = document.getElementById('pagination');
  if (totalPages <= 1) {
    el.innerHTML = '';
    return;
  }

  let html = `<button ${currentPage <= 1 ? 'disabled' : ''} onclick="goPage(${currentPage - 1})">&laquo; Prev</button>`;

  const start = Math.max(1, currentPage - 2);
  const end = Math.min(totalPages, currentPage + 2);

  for (let i = start; i <= end; i++) {
    html += `<button class="${i === currentPage ? 'active' : ''}" onclick="goPage(${i})">${i}</button>`;
  }

  html += `<button ${currentPage >= totalPages ? 'disabled' : ''} onclick="goPage(${currentPage + 1})">Next &raquo;</button>`;
  html += `<span class="page-info">${currentTotal} total</span>`;
  el.innerHTML = html;
}

function goPage(p) {
  currentPage = p;
  loadDevices();
}

function onSearch() {
  currentSearch = document.getElementById('search-input').value;
  currentPage = 1;
  loadDevices();
}

function onFilter() {
  currentVendor = document.getElementById('filter-vendor').value;
  currentStatus = document.getElementById('filter-status').value;
  currentPage = 1;
  loadDevices();
}

// ---- Table Actions ----
function onTableAction(action, row) {
  if (action === 'edit') openEditModal(row);
  if (action === 'delete') deleteDevice(row.id, row.name);
}

// ---- Modal ----
function openAddModal() {
  editingId = null;
  document.getElementById('modal-title').textContent = 'Add Device';
  document.getElementById('modal-submit-btn').textContent = 'Create';
  document.getElementById('device-id').value = '';
  document.getElementById('device-name').value = '';
  document.getElementById('device-ip').value = '';
  document.getElementById('device-vendor').value = '';
  document.getElementById('device-model').value = '';
  document.getElementById('device-status').value = '';
  document.getElementById('device-modal').classList.add('active');
}

function openEditModal(row) {
  editingId = row.id;
  document.getElementById('modal-title').textContent = 'Edit Device';
  document.getElementById('modal-submit-btn').textContent = 'Update';
  document.getElementById('device-id').value = row.id;
  document.getElementById('device-name').value = row.name;
  document.getElementById('device-ip').value = row.ip_address;
  document.getElementById('device-vendor').value = row.vendor;
  document.getElementById('device-model').value = row.model;
  document.getElementById('device-status').value = row.status;
  document.getElementById('device-modal').classList.add('active');
}

function closeModal() {
  document.getElementById('device-modal').classList.remove('active');
}

async function submitDevice(e) {
  e.preventDefault();
  const payload = {
    name:       document.getElementById('device-name').value.trim(),
    ip_address: document.getElementById('device-ip').value.trim(),
    vendor:     document.getElementById('device-vendor').value.trim(),
    model:      document.getElementById('device-model').value.trim(),
    status:     document.getElementById('device-status').value,
  };

  try {
    if (editingId) {
      await ApiClient.put('/devices/' + editingId, payload);
      showToast('Device updated successfully', 'success');
    } else {
      await ApiClient.post('/devices', payload);
      showToast('Device created successfully', 'success');
    }
    closeModal();
    loadDevicePage();
  } catch (e) {
    showToast(e.message, 'error');
  }
}

async function deleteDevice(id, name) {
  if (!confirm(`Delete device "${name}"?`)) return;
  try {
    await ApiClient.delete('/devices/' + id);
    showToast('Device deleted', 'success');
    // If we deleted the last item on the page, go back one page
    if (document.querySelectorAll('#device-table tbody tr').length <= 1 && currentPage > 1) {
      currentPage--;
    }
    loadDevicePage();
  } catch (e) {
    showToast(e.message, 'error');
  }
}

// ---- Toast ----
function showToast(message, type) {
  const container = document.getElementById('toast-container');
  const toast = document.createElement('div');
  toast.className = `toast toast-${type}`;
  toast.textContent = message;
  container.appendChild(toast);
  setTimeout(() => toast.remove(), 3200);
}
