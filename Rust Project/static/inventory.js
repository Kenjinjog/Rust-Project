document.addEventListener('DOMContentLoaded', () => {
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
        const container = document.getElementById('inventory-container');
        container.innerHTML = ''; // Clear previous content

        if (inventoryItems.length === 0) {
            container.innerHTML = '<p>Your inventory is empty. Go roll for some rewards!</p>';
            return;
        }

        inventoryItems.forEach(item => {
            container.appendChild(createCard(item));
        });
    } catch (error) {
        console.error('Error loading inventory:', error);
        document.getElementById('inventory-container').innerHTML = '<p>Could not load inventory.</p>';
    }
}

function createCard(item) {
    const card = document.createElement('div');
    card.className = 'reward-display';
    if (item.locked) card.classList.add('locked');
    card.dataset.id = item.id;
    card.style.borderColor = item.rarity.color;
    card.onclick = () => toggleSelect(card);

    card.innerHTML = `
        <div class="card-checkbox"><i class="fas fa-check"></i></div>
        <div class="lock-icon"><i class="fas ${item.locked ? 'fa-lock' : 'fa-lock-open'}"></i></div>
        <div class="reward-icon" style="color: ${item.rarity.color};">
            <i class="fas ${item.icon}"></i>
        </div>
        <div class="reward-rarity" style="color: ${item.rarity.color};">
            ${item.rarity.label}
        </div>
        <div class="reward-chance">${item.chance_denominator > 0 ? `(1 in ${item.chance_denominator.toLocaleString()})` : ''}</div>
        <div class="reward-name">${item.name}</div>
        <div class="reward-value">+${item.value} coins</div>
    `;

    const rewardNameEl = card.querySelector('.reward-name');
    rewardNameEl.style.fontFamily = item.font_family || "'Segoe UI', Tahoma, Geneva, Verdana, sans-serif";

    const rewardIconEl = card.querySelector('.reward-icon');
    if (!item.icon) {
        rewardIconEl.style.display = 'none';
        rewardIconEl.innerHTML = '';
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
        await fetch('/api/inventory/toggle-lock', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ id }),
        });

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