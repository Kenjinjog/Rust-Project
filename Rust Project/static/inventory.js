document.addEventListener('DOMContentLoaded', () => {
    document.getElementById('inventory-search').addEventListener('input', renderInventory);
    document.getElementById('rarity-filter').addEventListener('change', renderInventory);
    document.getElementById('sort-order').addEventListener('change', renderInventory);
    loadInventory();
});
let inventoryItems = [];
async function loadInventory() {
    try {
        const response = await fetch('/api/inventory'); 
        if (!response.ok) {
            throw new Error('Failed to fetch inventory');
        }
        inventoryItems = await response.json();
        const rarities = [...new Set(inventoryItems.map(item => item.rarity.label))].sort();
        document.getElementById('rarity-filter').innerHTML = '<option value="all">All rarities</option>' + rarities.map(rarity => `<option value="${escapeHtml(rarity)}">${escapeHtml(rarity)}</option>`).join('');
        renderInventory();
    } catch (error) {
        console.error('Error loading inventory:', error);
        document.getElementById('inventory-container').innerHTML = '<p>Could not load inventory.</p>';
    }
}

function createCard(item) {
    const card = document.createElement('div');
    card.className = `reward-display${item.image_url ? ' has-image' : ''}`;
    card.setAttribute('role', 'button');
    card.setAttribute('tabindex', '0');
    if (item.locked) card.classList.add('locked');
    card.dataset.id = item.id;
    card.style.borderColor = item.rarity.color;
    card.style.setProperty('--card-rarity', item.rarity.color);
    card.onclick = () => toggleSelect(card);
    card.onkeydown = (event) => {
        if (event.key === 'Enter' || event.key === ' ') {
            event.preventDefault();
            toggleSelect(card);
        }
    };

    card.innerHTML = `
        ${item.image_url ? `<img class="reward-card-image" src="${escapeHtml(item.image_url)}" alt="${escapeHtml(item.name)} image" loading="lazy">` : ''}
        <div class="card-checkbox"><i class="fas fa-check"></i></div>
        <div class="lock-icon"><i class="fas ${item.locked ? 'fa-lock' : 'fa-lock-open'}"></i></div>
        <div class="reward-rarity" style="color: ${item.rarity.color};">
            ${escapeHtml(item.rarity.label)}
        </div>
        <div class="reward-chance">${item.chance_denominator > 0 ? `(1 in ${item.chance_denominator.toLocaleString()})` : ''}</div>
        <div class="reward-name">${escapeHtml(item.name)}</div>
        <div class="reward-value">+${item.value} coins</div>
    `;

    const rewardNameEl = card.querySelector('.reward-name');
    rewardNameEl.style.fontFamily = item.font_family || "'Segoe UI', Tahoma, Geneva, Verdana, sans-serif";

    const checkboxEl = card.querySelector('.card-checkbox');
    const lockEl = card.querySelector('.lock-icon');
    checkboxEl.style.left = 'auto';
    checkboxEl.style.right = '15px';
    lockEl.style.left = '15px';
    lockEl.style.right = 'auto';
    const rewardImageEl = card.querySelector('.reward-card-image');
    if (rewardImageEl) {
        rewardImageEl.addEventListener('error', () => {
            rewardImageEl.remove();
        }, { once: true });
    }

    card.querySelector('.lock-icon').onclick = (e) => {
        e.stopPropagation();
        toggleLock(card);
    };

    return card;
}

function toggleSelect(card) {
    if (card.classList.contains('locked')) return;
    card.classList.toggle('selected');
    const checkbox = card.querySelector('.card-checkbox .fa-check');
    checkbox.style.opacity = card.classList.contains('selected') ? '1' : '0';
}

async function toggleLock(card) {
    const id = card.dataset.id;
    const isLocked = card.classList.contains('locked');

    try {
        const response = await fetch('/api/inventory/toggle-lock', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ id }),
        });

        if (!response.ok) throw new Error('Failed to update lock state');
        card.classList.toggle('locked');
        card.querySelector('.lock-icon i').className = `fas ${!isLocked ? 'fa-lock' : 'fa-lock-open'}`;
        if (!isLocked) {
            card.classList.remove('selected');
            card.querySelector('.card-checkbox .fa-check').style.opacity = '0';
        }
    } catch (error) {
        console.error('Error toggling lock:', error);
    }
}

function selectAll() {
    document.querySelectorAll('.reward-display:not(.locked)').forEach(card => {
        if (!card.classList.contains('selected')) {
            toggleSelect(card);
        }
    });
}

async function deleteSelected() {
    const selectedCards = document.querySelectorAll('.reward-display.selected');
    if (selectedCards.length === 0) {
        alert('No items selected to delete.');
        return;
    }

    if (!confirm(`Are you sure you want to delete ${selectedCards.length} item(s)? This cannot be undone.`)) {
        return;
    }

    const idsToDelete = Array.from(selectedCards).map(card => card.dataset.id);

    try {
        const response = await fetch('/api/inventory/delete', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ ids: idsToDelete }),
        });

        if (response.ok) {
            // Remove the deleted cards from the DOM
            selectedCards.forEach(card => card.remove());
            if (document.querySelectorAll('.reward-display').length === 0) {
                document.getElementById('inventory-container').innerHTML = '<p>Your inventory is empty. Go roll for some rewards!</p>';
            }
        } else {
            throw new Error('Failed to delete items on the server.');
        }
    } catch (error) {
        console.error('Error deleting items:', error);
        alert('An error occurred while trying to delete items.');
    }
}

function renderInventory() {
    const container = document.getElementById('inventory-container');
    const query = document.getElementById('inventory-search').value.trim().toLowerCase();
    const rarity = document.getElementById('rarity-filter').value;
    const sort = document.getElementById('sort-order').value;
    const rarityRank = { Common: 1, Uncommon: 2, Rare: 3, Epic: 4, Legendary: 5, Mythic: 6, SECRET: 7, Challenged: 8 };
    let visible = inventoryItems.filter(item => item.name.toLowerCase().includes(query) && (rarity === 'all' || item.rarity.label === rarity));
    visible.sort((a, b) => sort === 'value' ? b.value - a.value : sort === 'rarity' ? (rarityRank[b.rarity.label] || 0) - (rarityRank[a.rarity.label] || 0) : sort === 'name' ? a.name.localeCompare(b.name) : inventoryItems.indexOf(b) - inventoryItems.indexOf(a));
    container.innerHTML = '';
    document.getElementById('inventory-summary').textContent = `${visible.length} of ${inventoryItems.length} rewards shown`;
    if (visible.length === 0) {
        container.innerHTML = '<p>No matching rewards found.</p>';
        return;
    }
    visible.forEach(item => container.appendChild(createCard(item)));
}

function escapeHtml(value) {
    const div = document.createElement('div');
    div.textContent = value ?? '';
    return div.innerHTML;
}
