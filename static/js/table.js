/**
 * Table — declarative table rendering with column definitions.
 */
const Table = {
  /**
   * @param {string}   containerId - DOM element id
   * @param {Array}    columns    - [{ key, label, render? }]
   * @param {Array}    rows       - data rows
   * @param {Function} onAction   - (action, row) => void
   */
  render(containerId, columns, rows, onAction) {
    const el = document.getElementById(containerId);
    if (!el) return;

    if (!rows || rows.length === 0) {
      el.innerHTML = `<div class="empty-state"><p>No data found.</p></div>`;
      return;
    }

    let html = '<table><thead><tr>';
    for (const col of columns) {
      html += `<th>${col.label}</th>`;
    }
    html += '<th style="width:140px">Actions</th>';
    html += '</tr></thead><tbody>';

    for (const row of rows) {
      html += '<tr>';
      for (const col of columns) {
        const val = row[col.key];
        html += `<td>${col.render ? col.render(val, row) : this._esc(val)}</td>`;
      }
      html += `<td class="actions-cell">
        <button class="btn btn-sm btn-secondary" data-action="edit" data-id="${row.id}">Edit</button>
        <button class="btn btn-sm btn-danger" data-action="delete" data-id="${row.id}">Delete</button>
      </td>`;
      html += '</tr>';
    }

    html += '</tbody></table>';
    el.innerHTML = html;

    // Attach event listeners
    el.querySelectorAll('[data-action]').forEach(btn => {
      btn.addEventListener('click', (e) => {
        const action = btn.dataset.action;
        const id = parseInt(btn.dataset.id, 10);
        const row = rows.find(r => r.id === id);
        if (onAction) onAction(action, row);
      });
    });
  },

  _esc(s) {
    if (s === null || s === undefined) return '';
    return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
  },
};
