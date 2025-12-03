// js_async_await.js
// Tests: Async/await patterns, Promise handling, error handling
//
// EXPECTED RESULTS:
// Definitions:
//   - Async Function: fetchUserData
//   - Async Function: fetchMultiple
//   - Async Function: withRetry
//   - Async Function: parallelFetch
//   - Async Function: sequentialFetch
//   - Async Arrow: fetchWithTimeout
//
// Calls:
//   - fetchUserData → fetch, response.json
//   - fetchMultiple → Promise.all
//   - withRetry → attempt (recursive)
//   - parallelFetch → Promise.allSettled
//
// Async Patterns:
//   - Basic async/await
//   - Try/catch error handling
//   - Promise.all for parallel
//   - Promise.race for racing
//   - Promise.allSettled for all results

/**
 * Async/await patterns for testing async function parsing.
 * Tests various async patterns and Promise APIs.
 */

/**
 * Basic async function with await
 */
async function fetchUserData(userId) {
    const url = `https://api.example.com/users/${userId}`;
    
    try {
        const response = await fetch(url);  // Call: fetch (awaited)
        
        if (!response.ok) {
            throw new Error(`HTTP error: ${response.status}`);  // Call: Error constructor
        }
        
        const userData = await response.json();  // Call: Response.prototype.json (awaited)
        console.log('Fetched user:', userData.name);  // Call: console.log
        
        return userData;
    } catch (error) {
        console.error('Fetch failed:', error.message);  // Call: console.error
        throw error;
    }
}

/**
 * Async function with multiple awaits in sequence
 */
async function fetchUserWithPosts(userId) {
    // Sequential fetches
    const user = await fetchUserData(userId);  // Call: fetchUserData (awaited)
    const postsUrl = `https://api.example.com/users/${userId}/posts`;
    const postsResponse = await fetch(postsUrl);  // Call: fetch (awaited)
    const posts = await postsResponse.json();  // Call: json (awaited)
    
    return {
        ...user,
        posts
    };
}

/**
 * Parallel fetching with Promise.all
 */
async function fetchMultiple(userIds) {
    // Create array of promises
    const fetchPromises = userIds.map(id => {
        return fetchUserData(id);  // Call: fetchUserData (returns Promise)
    });
    
    try {
        // Wait for all in parallel
        const users = await Promise.all(fetchPromises);  // Call: Promise.all (awaited)
        console.log(`Fetched ${users.length} users`);  // Call: console.log
        return users;
    } catch (error) {
        console.error('One or more fetches failed:', error);  // Call: console.error
        throw error;
    }
}

/**
 * Promise.allSettled for handling mixed results
 */
async function parallelFetch(urls) {
    const fetchPromises = urls.map(url => fetch(url));  // Call: fetch
    
    // Get all results, successful or failed
    const results = await Promise.allSettled(fetchPromises);  // Call: Promise.allSettled
    
    const successful = results
        .filter(r => r.status === 'fulfilled')  // Call: filter
        .map(r => r.value);  // Call: map
    
    const failed = results
        .filter(r => r.status === 'rejected')  // Call: filter
        .map(r => r.reason);  // Call: map
    
    console.log(`Success: ${successful.length}, Failed: ${failed.length}`);  // Call: console.log
    
    return { successful, failed };
}

/**
 * Promise.race for timeout pattern
 */
async function fetchWithTimeout(url, timeoutMs = 5000) {
    const fetchPromise = fetch(url);  // Call: fetch
    
    const timeoutPromise = new Promise((_, reject) => {
        setTimeout(() => {
            reject(new Error('Request timed out'));  // Call: Error constructor
        }, timeoutMs);
    });
    
    try {
        // Race between fetch and timeout
        const response = await Promise.race([fetchPromise, timeoutPromise]);  // Call: Promise.race
        return await response.json();  // Call: json
    } catch (error) {
        console.error('Fetch failed or timed out:', error);  // Call: console.error
        throw error;
    }
}

/**
 * Async function with retry logic
 */
async function withRetry(asyncFn, maxRetries = 3, delay = 1000) {
    let lastError;
    
    for (let attempt = 1; attempt <= maxRetries; attempt++) {
        try {
            const result = await asyncFn();  // Call: asyncFn (awaited)
            return result;
        } catch (error) {
            lastError = error;
            console.warn(`Attempt ${attempt} failed:`, error.message);  // Call: console.warn
            
            if (attempt < maxRetries) {
                // Wait before retry
                await sleep(delay * attempt);  // Call: sleep (awaited)
            }
        }
    }
    
    throw lastError;
}

/**
 * Helper: Promise-based sleep
 */
function sleep(ms) {
    return new Promise(resolve => {
        setTimeout(resolve, ms);  // Call: setTimeout
    });
}

/**
 * Sequential execution with reduce
 */
async function sequentialFetch(urls) {
    const results = [];
    
    // Process URLs one by one
    for (const url of urls) {
        const response = await fetch(url);  // Call: fetch (awaited, sequential)
        const data = await response.json();  // Call: json (awaited)
        results.push(data);  // Call: push
    }
    
    return results;
}

/**
 * Async arrow function expression
 */
const processAsync = async (items) => {
    const processed = await Promise.all(
        items.map(async (item) => {
            // Async arrow inside map
            const result = await transformItem(item);  // Call: transformItem (awaited)
            return result;
        })
    );
    
    return processed.filter(item => item !== null);  // Call: filter
};

/**
 * Async method in class
 */
class ApiClient {
    constructor(baseUrl) {
        this.baseUrl = baseUrl;
    }
    
    async get(endpoint) {
        const url = `${this.baseUrl}${endpoint}`;
        const response = await fetch(url);  // Call: fetch
        
        if (!response.ok) {
            throw new Error(`GET failed: ${response.status}`);
        }
        
        return response.json();  // Call: json
    }
    
    async post(endpoint, data) {
        const url = `${this.baseUrl}${endpoint}`;
        const response = await fetch(url, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(data)  // Call: JSON.stringify
        });
        
        return response.json();
    }
}

// Helper function (stub)
async function transformItem(item) {
    return item;
}

export {
    fetchUserData,
    fetchUserWithPosts,
    fetchMultiple,
    parallelFetch,
    fetchWithTimeout,
    withRetry,
    sequentialFetch,
    processAsync,
    ApiClient
};
