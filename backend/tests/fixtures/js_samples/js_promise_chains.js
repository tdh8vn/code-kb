// js_promise_chains.js
// Tests: Promise chain callbacks with nested calls (REQ-16)
//
// EXPECTED RESULTS - Callback Body Calls:
//
// fetchUserData function:
//   Line 23: fetch() - top-level call
//   Line 24 (then callback): response.json() - CALLBACK BODY CALL
//   Line 25 (then callback): validateUser() - CALLBACK BODY CALL
//   Line 26 (then callback): enrichUserData() - CALLBACK BODY CALL
//   Line 27 (catch callback): console.error() - CALLBACK BODY CALL
//   Line 28 (catch callback): createDefaultUser() - CALLBACK BODY CALL
//   Line 29 (finally callback): cleanupConnection() - CALLBACK BODY CALL
//
// processOrders function:
//   Line 42: getOrders() - top-level call
//   Line 44 (then callback): orders.filter() - CALLBACK BODY CALL
//   Line 44 (filter callback): order.isValid() - NESTED CALLBACK BODY CALL
//   Line 45 (then callback): validOrders.map() - CALLBACK BODY CALL
//   Line 45 (map callback): calculateTotal() - NESTED CALLBACK BODY CALL
//   Line 46 (then callback): Promise.all() - CALLBACK BODY CALL
//   Line 47 (catch callback): logError() - CALLBACK BODY CALL
//
// nestedPromiseChain function:
//   Line 61: db.connect() - top-level call
//   Line 62 (then callback): db.query() - CALLBACK BODY CALL
//   Line 64 (then callback): result.rows.map() - CALLBACK BODY CALL
//   Line 64 (map callback): transformRow() - NESTED CALLBACK BODY CALL
//   Line 65 (then callback): Promise.all() - CALLBACK BODY CALL
//   Line 65 (all callback): processResults() - NESTED CALLBACK BODY CALL
//   Line 67 (catch callback): handleError() - CALLBACK BODY CALL
//   Line 68 (catch callback): db.rollback() - CALLBACK BODY CALL
//   Line 69 (finally callback): db.close() - CALLBACK BODY CALL
//
// Total Callback Body Calls: 20+
// Nesting Levels: Up to 3 (promise -> then -> map)

/**
 * Test Promise chain patterns with various callback nesting levels.
 * Critical for REQ-16: Callback Body Call Tracking
 */

/**
 * Simple promise chain with .then(), .catch(), .finally()
 */
function fetchUserData(userId) {
    return fetch(`/api/users/${userId}`)
        .then(response => response.json())           // Call: response.json()
        .then(user => validateUser(user))            // Call: validateUser()
        .then(validUser => enrichUserData(validUser))  // Call: enrichUserData()
        .catch(error => {
            console.error('Fetch failed:', error);   // Call: console.error()
            return createDefaultUser();               // Call: createDefaultUser()
        })
        .finally(() => cleanupConnection());         // Call: cleanupConnection()
}

/**
 * Promise chain with nested array method callbacks
 */
function processOrders(customerId) {
    return getOrders(customerId)                     // Call: getOrders()
        .then(orders => {
            const validOrders = orders.filter(order => order.isValid());  // Calls: orders.filter, order.isValid
            const totals = validOrders.map(order => calculateTotal(order)); // Calls: validOrders.map, calculateTotal
            return Promise.all(totals);               // Call: Promise.all()
        })
        .catch(error => logError(error));            // Call: logError()
}

/**
 * Deeply nested promise chain
 * Promise -> .then() -> .map() -> .then()
 */
function nestedPromiseChain(query) {
    return db.connect()                               // Call: db.connect()
        .then(connection => {
            return db.query(connection, query)        // Call: db.query()
                .then(result => {
                    const processed = result.rows.map(row => transformRow(row));  // Calls: result.rows.map, transformRow
                    return Promise.all(processed.map(item => processResults(item)));  // Calls: Promise.all, map, processResults
                });
        })
        .catch(error => {
            handleError(error);                       // Call: handleError()
            return db.rollback();                     // Call: db.rollback()
        })
        .finally(() => db.close());                  // Call: db.close()
}

/**
 * Promise.all with multiple callbacks
 */
function parallelOperations(items) {
    return Promise.all([
        fetchData(items[0]),                          // Call: fetchData()
        processItem(items[1]).then(r => validate(r)), // Calls: processItem, validate
        items[2].async().then(x => transform(x))      // Calls: items[2].async, transform
    ])
    .then(results => {
        const combined = combineResults(results);     // Call: combineResults()
        return saveToDatabase(combined);              // Call: saveToDatabase()
    })
    .catch(errors => {
        errors.forEach(e => logError(e));             // Calls: errors.forEach, logError
        return getDefaultResults();                   // Call: getDefaultResults()
    });
}

/**
 * Promise.race with callbacks
 */
function timeoutOperation(operation, timeout) {
    return Promise.race([
        operation.execute(),                          // Call: operation.execute()
        new Promise((_, reject) =>
            setTimeout(() => reject(new Error('Timeout')), timeout)  // Calls: setTimeout, Error
        )
    ])
    .then(result => processResult(result))           // Call: processResult()
    .catch(error => handleTimeout(error));           // Call: handleTimeout()
}

/**
 * Async/await with try-catch (still uses promises internally)
 */
async function asyncAwaitPattern(id) {
    try {
        const user = await fetchUser(id);             // Call: fetchUser()
        const profile = await getProfile(user.id);    // Call: getProfile()
        const enriched = await enrichData(profile);   // Call: enrichData()
        return saveUser(enriched);                    // Call: saveUser()
    } catch (error) {
        logError(error);                              // Call: logError()
        return null;
    } finally {
        cleanup();                                    // Call: cleanup()
    }
}

/**
 * Promise constructor with callbacks
 */
function customPromise(value) {
    return new Promise((resolve, reject) => {
        if (isValid(value)) {                         // Call: isValid()
            const processed = processValue(value);    // Call: processValue()
            resolve(processed);
        } else {
            const error = createError(value);         // Call: createError()
            reject(error);
        }
    })
    .then(result => transform(result))                // Call: transform()
    .catch(err => handleError(err));                  // Call: handleError()
}

// Helper functions (stubs)
function validateUser(user) { return user; }
function enrichUserData(user) { return user; }
function createDefaultUser() { return {}; }
function cleanupConnection() { }
function getOrders(id) { return Promise.resolve([]); }
function calculateTotal(order) { return 0; }
function logError(error) { }
function transformRow(row) { return row; }
function processResults(item) { return item; }
function handleError(error) { }
const db = {
    connect: () => Promise.resolve(),
    query: (conn, q) => Promise.resolve({ rows: [] }),
    rollback: () => Promise.resolve(),
    close: () => { }
};
function fetchData(item) { return Promise.resolve(item); }
function processItem(item) { return Promise.resolve(item); }
function validate(data) { return data; }
function transform(data) { return data; }
function combineResults(results) { return results; }
function saveToDatabase(data) { return Promise.resolve(); }
function getDefaultResults() { return []; }
function processResult(result) { return result; }
function handleTimeout(error) { }
function fetchUser(id) { return Promise.resolve({ id }); }
function getProfile(id) { return Promise.resolve({}); }
function enrichData(profile) { return profile; }
function saveUser(user) { return Promise.resolve(); }
function cleanup() { }
function isValid(value) { return true; }
function processValue(value) { return value; }
function createError(value) { return new Error('Invalid'); }

module.exports = {
    fetchUserData,
    processOrders,
    nestedPromiseChain,
    parallelOperations,
    timeoutOperation,
    asyncAwaitPattern,
    customPromise
};
