// js_array_methods.js
// Tests: Array method callbacks (.map, .filter, .reduce, etc.) with nested calls (REQ-16)
//
// EXPECTED RESULTS - Callback Body Calls:
//
// processUsers function:
//   Line 30: users.filter() - top-level call
//   Line 30 (filter callback): user.isActive() - CALLBACK BODY CALL
//   Line 31: .map() - chained call
//   Line 31 (map callback): user.getName() - CALLBACK BODY CALL
//
// calculateOrderTotals function:
//   Line 42: orders.map() - top-level call
//   Line 43 (map callback): order.items.reduce() - CALLBACK BODY CALL
//   Line 44 (reduce callback): item.getPrice() - NESTED CALLBACK BODY CALL
//   Line 44 (reduce callback): item.getQuantity() - NESTED CALLBACK BODY CALL
//
// complexChaining function:
//   Line 59: data.filter() - top-level call
//   Line 59 (filter callback): item.isValid() - CALLBACK BODY CALL
//   Line 60: .map() - chained call
//   Line 60 (map callback): transform(item) - CALLBACK BODY CALL
//   Line 61: .sort() - chained call
//   Line 61 (sort callback): a.getPriority() - CALLBACK BODY CALL
//   Line 61 (sort callback): b.getPriority() - CALLBACK BODY CALL
//   Line 62: .slice() - chained call
//   Line 63: .forEach() - chained call
//   Line 63 (forEach callback): process(item) - CALLBACK BODY CALL
//
// nestedArrayMethods function:
//   Line 74: categories.flatMap() - top-level call
//   Line 75 (flatMap callback): cat.products.filter() - CALLBACK BODY CALL
//   Line 75 (filter callback): p.inStock() - NESTED CALLBACK BODY CALL
//   Line 76 (flatMap callback): filtered.map() - CALLBACK BODY CALL
//   Line 76 (map callback): enrichProduct(p) - NESTED CALLBACK BODY CALL
//
// Total Callback Body Calls: 15+
// Nesting Levels: Up to 3 (flatMap -> filter -> method call)

/**
 * Test array method callbacks with various nesting patterns.
 * Critical for REQ-16: Callback Body Call Tracking
 */

/**
 * Simple map and filter chain
 */
function processUsers(users) {
    return users
        .filter(user => user.isActive())          // Calls: users.filter, user.isActive
        .map(user => user.getName())              // Calls: map (chained), user.getName
        .sort();
}

/**
 * Reduce with nested calculations
 */
function calculateOrderTotals(orders) {
    return orders.map(order => {                  // Call: orders.map
        return order.items.reduce((sum, item) => {  // Call: order.items.reduce
            const price = item.getPrice();        // Call: item.getPrice
            const qty = item.getQuantity();       // Call: item.getQuantity
            return sum + (price * qty);
        }, 0);
    });
}

/**
 * Complex method chaining with multiple callbacks
 */
function complexChaining(data) {
    return data
        .filter(item => item.isValid())           // Calls: data.filter, item.isValid
        .map(item => transform(item))             // Calls: map, transform
        .sort((a, b) => a.getPriority() - b.getPriority())  // Calls: sort, a.getPriority, b.getPriority
        .slice(0, 10)
        .forEach(item => process(item));          // Calls: forEach, process
}

/**
 * Nested array methods (flatMap, filter, map)
 */
function nestedArrayMethods(categories) {
    return categories.flatMap(cat => {            // Call: categories.flatMap
        const filtered = cat.products.filter(p => p.inStock());  // Calls: cat.products.filter, p.inStock
        return filtered.map(p => enrichProduct(p));  // Calls: filtered.map, enrichProduct
    });
}

/**
 * Find and findIndex with callbacks
 */
function searchOperations(items, criteria) {
    const found = items.find(item => {            // Call: items.find
        return matchesCriteria(item, criteria);   // Call: matchesCriteria
    });

    const index = items.findIndex(item => {       // Call: items.findIndex
        return isTarget(item);                    // Call: isTarget
    });

    return { found, index };
}

/**
 * Some and every with callbacks
 */
function validationOperations(records) {
    const hasValid = records.some(record => {     // Call: records.some
        return validateRecord(record);            // Call: validateRecord
    });

    const allValid = records.every(record => {    // Call: records.every
        return checkIntegrity(record);            // Call: checkIntegrity
    });

    return hasValid && allValid;
}

/**
 * Reduce with complex accumulator
 */
function groupByCategory(items) {
    return items.reduce((acc, item) => {          // Call: items.reduce
        const category = item.getCategory();      // Call: item.getCategory
        if (!acc[category]) {
            acc[category] = [];
        }
        const processed = processItem(item);      // Call: processItem
        acc[category].push(processed);
        return acc;
    }, {});
}

/**
 * ReduceRight with calculations
 */
function reverseCalculation(numbers) {
    return numbers.reduceRight((acc, num) => {    // Call: numbers.reduceRight
        const squared = calculateSquare(num);     // Call: calculateSquare
        const result = applyFormula(acc, squared);  // Call: applyFormula
        return result;
    }, 0);
}

/**
 * Multiple nested forEach loops
 */
function nestedForEach(matrix) {
    matrix.forEach(row => {                       // Call: matrix.forEach
        row.forEach(cell => {                     // Call: row.forEach
            const value = cell.getValue();        // Call: cell.getValue
            processCell(value);                   // Call: processCell
            updateStats(value);                   // Call: updateStats
        });
    });
}

/**
 * Array from with mapping callback
 */
function generateSequence(length) {
    return Array.from({ length }, (_, index) => {  // Call: Array.from
        const value = calculateValue(index);      // Call: calculateValue
        return formatValue(value);                // Call: formatValue
    });
}

/**
 * Combination of array methods with object methods
 */
function complexProcessing(dataset) {
    return dataset
        .filter(item => item.isValid())           // Calls: dataset.filter, item.isValid
        .map(item => ({
            id: item.getId(),                     // Call: item.getId
            name: item.getName(),                 // Call: item.getName
            value: calculateValue(item)           // Call: calculateValue
        }))
        .sort((a, b) => compareItems(a, b))       // Calls: sort (chained), compareItems
        .reduce((acc, item) => {                  // Call: reduce (chained)
            const key = generateKey(item);        // Call: generateKey
            acc[key] = transformItem(item);       // Call: transformItem
            return acc;
        }, {});
}

/**
 * Chained flat and flatMap
 */
function flattenAndProcess(nestedArrays) {
    return nestedArrays
        .flat()                                   // Call: nestedArrays.flat
        .flatMap(item => {                        // Call: flatMap (chained)
            const expanded = expandItem(item);    // Call: expandItem
            return expanded.map(e => process(e)); // Calls: expanded.map, process
        })
        .filter(result => isValid(result));       // Calls: filter (chained), isValid
}

/**
 * Array callback with multiple statements
 */
function multiStatementCallback(items) {
    return items.map(item => {                    // Call: items.map
        const validated = validate(item);         // Call: validate
        const enriched = enrich(validated);       // Call: enrich
        const formatted = format(enriched);       // Call: format
        logProcessing(item);                      // Call: logProcessing
        return formatted;
    });
}

// Helper functions (stubs)
function transform(item) { return item; }
function process(item) { }
function enrichProduct(product) { return product; }
function matchesCriteria(item, criteria) { return true; }
function isTarget(item) { return false; }
function validateRecord(record) { return true; }
function checkIntegrity(record) { return true; }
function processItem(item) { return item; }
function calculateSquare(num) { return num * num; }
function applyFormula(acc, val) { return acc + val; }
function processCell(value) { }
function updateStats(value) { }
function calculateValue(index) { return index; }
function formatValue(value) { return value; }
function compareItems(a, b) { return 0; }
function generateKey(item) { return item.id; }
function transformItem(item) { return item; }
function expandItem(item) { return [item]; }
function isValid(item) { return true; }
function validate(item) { return item; }
function enrich(item) { return item; }
function format(item) { return item; }
function logProcessing(item) { }

module.exports = {
    processUsers,
    calculateOrderTotals,
    complexChaining,
    nestedArrayMethods,
    searchOperations,
    validationOperations,
    groupByCategory,
    reverseCalculation,
    nestedForEach,
    generateSequence,
    complexProcessing,
    flattenAndProcess,
    multiStatementCallback
};
