// js_callback_nested.js
// Tests: Nested callbacks, callback hell patterns, call tracking inside callbacks (REQ-16)
//
// EXPECTED RESULTS:
// Definitions:
//   - Function: readFileCallback
//   - Function: processDataCallback
//   - Function: callbackHellExample
//   - Function: nestedEventHandlers
//
// Calls INSIDE callbacks (critical for REQ-16):
//   - fs.readFile callback → JSON.parse
//   - fs.readFile callback → processData
//   - processData callback → result.map
//   - setTimeout callback → console.log
//   - addEventListener callback → event.preventDefault
//   - fetch.then callback → response.json
//
// Callback Patterns:
//   - Error-first callback (Node.js style)
//   - Event listener callback
//   - setTimeout/setInterval callback
//   - Promise .then() callback

/**
 * Nested callback patterns for testing call tracking inside callbacks.
 * Critical for REQ-16: Callback Body Call Tracking
 */

// Simulated fs module for demonstration
const fs = {
    readFile: (path, encoding, callback) => {
        setTimeout(() => {
            callback(null, '{"data": "test"}');
        }, 100);
    },
    writeFile: (path, data, callback) => {
        setTimeout(() => {
            callback(null);
        }, 100);
    }
};

/**
 * Error-first callback pattern (Node.js style)
 * Calls inside callback: JSON.parse, processData
 */
function readFileCallback(filePath, onComplete) {
    fs.readFile(filePath, 'utf8', (err, data) => {
        if (err) {
            console.error('Read error:', err);  // Call: console.error
            onComplete(err, null);
            return;
        }
        
        // Calls INSIDE the callback
        const parsed = JSON.parse(data);  // Call: JSON.parse
        const processed = processData(parsed);  // Call: processData
        
        onComplete(null, processed);
    });
}

/**
 * Callback that takes another callback
 */
function processData(data) {
    return data;
}

function processDataCallback(data, callback) {
    setTimeout(() => {
        // Calls inside setTimeout callback
        const result = data.items.map(item => {
            // Call inside map callback
            return item.value.toUpperCase();  // Call: String.prototype.toUpperCase
        });
        
        const filtered = result.filter(item => {
            // Call inside filter callback
            return item.length > 0;  // Call: String.prototype.length (property access)
        });
        
        callback(null, filtered);
    }, 50);
}

/**
 * Classic callback hell pattern
 * Multiple nested callbacks with calls at each level
 */
function callbackHellExample(userId, callback) {
    // Level 1: Get user
    getUser(userId, (err, user) => {
        if (err) {
            callback(err);
            return;
        }
        
        // Call inside level 1 callback
        console.log('Got user:', user.name);  // Call: console.log
        
        // Level 2: Get user's orders
        getOrders(user.id, (err, orders) => {
            if (err) {
                callback(err);
                return;
            }
            
            // Call inside level 2 callback
            const orderIds = orders.map(o => o.id);  // Call: Array.prototype.map
            console.log('Order IDs:', orderIds);  // Call: console.log
            
            // Level 3: Get order details
            getOrderDetails(orderIds[0], (err, details) => {
                if (err) {
                    callback(err);
                    return;
                }
                
                // Call inside level 3 callback
                const total = calculateTotal(details);  // Call: calculateTotal
                const formatted = formatCurrency(total);  // Call: formatCurrency
                
                callback(null, {
                    user,
                    orders,
                    firstOrderDetails: details,
                    total: formatted
                });
            });
        });
    });
}

/**
 * Event listener callbacks with nested calls
 */
function nestedEventHandlers(element) {
    // Click handler
    element.addEventListener('click', (event) => {
        // Calls inside click callback
        event.preventDefault();  // Call: Event.prototype.preventDefault
        event.stopPropagation();  // Call: Event.prototype.stopPropagation
        
        const target = event.target;
        const classList = target.classList;  // Property access
        
        // Nested setTimeout callback
        setTimeout(() => {
            // Call inside nested setTimeout
            classList.add('clicked');  // Call: DOMTokenList.prototype.add
            console.log('Delayed action');  // Call: console.log
        }, 100);
    });
    
    // Input handler with debounce callback
    let timeoutId = null;
    element.addEventListener('input', (event) => {
        // Call inside input callback
        const value = event.target.value;  // Property access
        clearTimeout(timeoutId);  // Call: clearTimeout
        
        timeoutId = setTimeout(() => {
            // Call inside debounce setTimeout
            validateInput(value);  // Call: validateInput
            updateUI(value);  // Call: updateUI
        }, 300);
    });
}

/**
 * Promise chain with callbacks
 * .then() callbacks with nested calls
 */
function promiseChainExample(url) {
    return fetch(url)  // Call: fetch
        .then((response) => {
            // Call inside .then callback
            if (!response.ok) {
                throw new Error('Network error');  // Call: Error constructor
            }
            return response.json();  // Call: Response.prototype.json
        })
        .then((data) => {
            // Call inside second .then callback
            const processed = processApiData(data);  // Call: processApiData
            const validated = validateData(processed);  // Call: validateData
            return validated;
        })
        .catch((error) => {
            // Call inside .catch callback
            console.error('Fetch error:', error);  // Call: console.error
            logError(error);  // Call: logError
            throw error;
        })
        .finally(() => {
            // Call inside .finally callback
            cleanupResources();  // Call: cleanupResources
            console.log('Request completed');  // Call: console.log
        });
}

// Helper functions (stubs)
function getUser(id, callback) { callback(null, { id, name: 'Test' }); }
function getOrders(userId, callback) { callback(null, [{ id: 1 }]); }
function getOrderDetails(orderId, callback) { callback(null, { items: [] }); }
function calculateTotal(details) { return 100; }
function formatCurrency(amount) { return `$${amount}`; }
function validateInput(value) { return true; }
function updateUI(value) { }
function processApiData(data) { return data; }
function validateData(data) { return data; }
function logError(error) { }
function cleanupResources() { }

module.exports = {
    readFileCallback,
    processDataCallback,
    callbackHellExample,
    nestedEventHandlers,
    promiseChainExample
};
