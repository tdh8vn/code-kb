// ts_generics.ts
// Tests: TypeScript generics - type parameters, constraints, conditional types
//
// EXPECTED RESULTS:
// Definitions:
//   - Interface: Result<T, E>
//   - Interface: Repository<T>
//   - Type Alias: Nullable<T>
//   - Type Alias: AsyncResult<T>
//   - Generic Class: Stack<T>
//   - Generic Function: first<T>
//   - Generic Function: merge<T extends object>
//
// Type Parameters:
//   - T, E (Result)
//   - T extends { id: string } (Repository)
//   - T extends object (merge)
//   - K extends keyof T (pick)
//
// Generic Patterns:
//   - Basic generics
//   - Constrained generics
//   - Multiple type parameters
//   - Default type parameters
//   - Conditional types

/**
 * TypeScript generics for testing type parameter parsing.
 * Tests generic interfaces, classes, functions, and type aliases.
 */

// Generic interface with multiple type parameters
interface Result<T, E = Error> {
    success: boolean;
    data?: T;
    error?: E;
}

// Generic interface with constraint
interface Repository<T extends { id: string }> {
    findById(id: string): Promise<T | null>;
    findAll(): Promise<T[]>;
    save(entity: T): Promise<T>;
    delete(id: string): Promise<boolean>;
}

// Generic type alias
type Nullable<T> = T | null;
type AsyncResult<T> = Promise<Result<T>>;
type KeysOf<T> = keyof T;

// Conditional type
type ArrayElement<T> = T extends (infer U)[] ? U : never;
type UnwrapPromise<T> = T extends Promise<infer U> ? U : T;

// Mapped type
type Readonly<T> = {
    readonly [P in keyof T]: T[P];
};

type Partial<T> = {
    [P in keyof T]?: T[P];
};

// Generic class
class Stack<T> {
    private items: T[] = [];
    
    push(item: T): void {
        this.items.push(item);
    }
    
    pop(): T | undefined {
        return this.items.pop();
    }
    
    peek(): T | undefined {
        return this.items[this.items.length - 1];
    }
    
    isEmpty(): boolean {
        return this.items.length === 0;
    }
    
    // Generic method within generic class
    map<U>(fn: (item: T) => U): Stack<U> {
        const newStack = new Stack<U>();
        for (const item of this.items) {
            newStack.push(fn(item));
        }
        return newStack;
    }
}

// Generic class with constraint
class EntityManager<T extends { id: string; createdAt: Date }> {
    private entities: Map<string, T> = new Map();
    
    add(entity: T): void {
        this.entities.set(entity.id, entity);
    }
    
    get(id: string): T | undefined {
        return this.entities.get(id);
    }
    
    getAll(): T[] {
        return Array.from(this.entities.values());
    }
    
    // Method returns different generic
    getIds(): string[] {
        return Array.from(this.entities.keys());
    }
}

// Generic function with single type parameter
function first<T>(items: T[]): T | undefined {
    return items[0];
}

// Generic function with constraint
function merge<T extends object, U extends object>(obj1: T, obj2: U): T & U {
    return { ...obj1, ...obj2 };
}

// Generic function with multiple type parameters
function pick<T, K extends keyof T>(obj: T, keys: K[]): Pick<T, K> {
    const result = {} as Pick<T, K>;
    for (const key of keys) {
        result[key] = obj[key];
    }
    return result;
}

// Generic function with default type parameter
function createArray<T = string>(length: number, value: T): T[] {
    return Array(length).fill(value);
}

// Generic async function
async function fetchData<T>(url: string): Promise<Result<T>> {
    try {
        const response = await fetch(url);
        const data: T = await response.json();
        return { success: true, data };
    } catch (error) {
        return { success: false, error: error as Error };
    }
}

// Generic with factory pattern
function createRepository<T extends { id: string }>(): Repository<T> {
    const storage = new Map<string, T>();
    
    return {
        async findById(id: string): Promise<T | null> {
            return storage.get(id) || null;
        },
        
        async findAll(): Promise<T[]> {
            return Array.from(storage.values());
        },
        
        async save(entity: T): Promise<T> {
            storage.set(entity.id, entity);
            return entity;
        },
        
        async delete(id: string): Promise<boolean> {
            return storage.delete(id);
        }
    };
}

// Utility types using generics
type DeepReadonly<T> = {
    readonly [P in keyof T]: T[P] extends object ? DeepReadonly<T[P]> : T[P];
};

type DeepPartial<T> = {
    [P in keyof T]?: T[P] extends object ? DeepPartial<T[P]> : T[P];
};

// Generic with union constraint
function process<T extends string | number>(value: T): T {
    console.log('Processing:', value);
    return value;
}

// Example entity types for testing
interface User {
    id: string;
    name: string;
    email: string;
    createdAt: Date;
}

interface Post {
    id: string;
    title: string;
    content: string;
    authorId: string;
    createdAt: Date;
}

// Usage examples (for type checking)
const userRepo: Repository<User> = createRepository<User>();
const postManager = new EntityManager<Post>();
const stringStack = new Stack<string>();
const numberStack = stringStack.map(s => parseInt(s, 10));

export {
    Result,
    Repository,
    Nullable,
    AsyncResult,
    Stack,
    EntityManager,
    first,
    merge,
    pick,
    createArray,
    fetchData,
    createRepository,
    DeepReadonly,
    DeepPartial
};
