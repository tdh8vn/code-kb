// js_arrow_function_simple.js
// Tests: Arrow function definitions and calls
//
// EXPECTED RESULTS:
// Definitions:
//   - Function: add (arrow)
//   - Function: multiply (arrow)
//   - Function: greet (arrow)
//   - Function: processItems (arrow with block)
//   - Constant: PI
//   - Constant: config (object)
//
// Arrow Function Styles:
//   - Concise body: (a, b) => a + b
//   - Block body: (items) => { ... }
//   - Single param no parens: x => x * 2
//   - No params: () => console.log('hello')
//
// Calls:
//   - processItems → item.toUpperCase
//   - processItems → result.push
//   - greet → console.log

/**
 * Arrow function samples for testing parser functionality.
 * Tests various arrow function syntaxes and patterns.
 */

// Concise arrow functions (expression body)
const add = (a, b) => a + b;
const multiply = (a, b) => a * b;
const double = x => x * 2;  // Single param, no parens
const getTimestamp = () => Date.now();  // No params

// Constants
const PI = 3.14159;
const config = {
    apiUrl: 'https://api.example.com',
    timeout: 5000
};

// Arrow function with template literal
const greet = (name) => {
    const message = `Hello, ${name}!`;
    console.log(message);  // Call: console.log
    return message;
};

// Arrow function with block body
const processItems = (items) => {
    const result = [];
    for (const item of items) {
        const processed = item.toUpperCase();  // Call: String.prototype.toUpperCase
        result.push(processed);  // Call: Array.prototype.push
    }
    return result;
};

// Arrow function returning object (wrapped in parens)
const createUser = (name, email) => ({
    name,
    email,
    createdAt: new Date()  // Call: Date constructor
});

// Higher-order function returning arrow function
const createMultiplier = (factor) => {
    return (value) => value * factor;  // Returns arrow function
};

// Arrow function with destructuring
const getFullName = ({ firstName, lastName }) => `${firstName} ${lastName}`;

// Arrow function with rest parameters
const sum = (...numbers) => {
    return numbers.reduce((acc, num) => acc + num, 0);  // Call: Array.prototype.reduce
};

// Arrow function with default parameters
const greetWithDefault = (name = 'Guest', greeting = 'Hello') => {
    return `${greeting}, ${name}!`;
};

// Async arrow function
const fetchData = async (url) => {
    const response = await fetch(url);  // Call: fetch
    const data = await response.json();  // Call: Response.prototype.json
    return data;
};

// Arrow function in array methods
const numbers = [1, 2, 3, 4, 5];
const doubled = numbers.map(n => n * 2);  // Arrow in .map()
const evens = numbers.filter(n => n % 2 === 0);  // Arrow in .filter()
const total = numbers.reduce((acc, n) => acc + n, 0);  // Arrow in .reduce()

// IIFE with arrow function
const result = ((x, y) => {
    const sum = x + y;
    return sum * 2;
})(3, 4);

// Export arrow functions
export { add, multiply, greet, processItems, fetchData };
export default createUser;
