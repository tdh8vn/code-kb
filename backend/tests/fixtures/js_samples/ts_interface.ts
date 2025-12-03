// ts_interface.ts
// Tests: TypeScript interfaces, type declarations, class implementations
//
// EXPECTED RESULTS:
// Definitions:
//   - Interface: User
//   - Interface: UserService
//   - Interface: Logger (with optional methods)
//   - Interface: EventEmitter<T> (generic)
//   - Type: UserRole (union)
//   - Type: UserStatus (enum-like)
//   - Class: UserServiceImpl (implements UserService)
//   - Class: ConsoleLogger (implements Logger)
//
// Interface Features:
//   - Required properties
//   - Optional properties (?)
//   - Readonly properties
//   - Method signatures
//   - Index signatures
//   - Extending interfaces
//
// Implementations:
//   - UserServiceImpl implements UserService
//   - ConsoleLogger implements Logger

/**
 * TypeScript interfaces for testing interface parsing and implementation tracking.
 * Tests interface definitions, extension, and class implementations.
 */

// Type aliases
type UserRole = 'admin' | 'user' | 'guest';
type UserStatus = 'active' | 'inactive' | 'pending';
type UUID = string;

// Basic interface
interface User {
    readonly id: UUID;
    name: string;
    email: string;
    role: UserRole;
    status: UserStatus;
    createdAt: Date;
    updatedAt?: Date;  // Optional property
}

// Interface with method signatures
interface UserService {
    findById(id: UUID): Promise<User | null>;
    findByEmail(email: string): Promise<User | null>;
    findAll(options?: FindOptions): Promise<User[]>;
    create(data: CreateUserData): Promise<User>;
    update(id: UUID, data: UpdateUserData): Promise<User>;
    delete(id: UUID): Promise<boolean>;
}

// Supporting types
interface FindOptions {
    limit?: number;
    offset?: number;
    orderBy?: keyof User;
    order?: 'asc' | 'desc';
}

interface CreateUserData {
    name: string;
    email: string;
    role?: UserRole;
}

interface UpdateUserData {
    name?: string;
    email?: string;
    role?: UserRole;
    status?: UserStatus;
}

// Interface with optional methods
interface Logger {
    log(message: string): void;
    error(message: string, error?: Error): void;
    warn?(message: string): void;  // Optional method
    debug?(message: string): void;  // Optional method
}

// Interface extending another interface
interface AuditableUser extends User {
    lastLoginAt?: Date;
    loginCount: number;
    auditLog: AuditEntry[];
}

interface AuditEntry {
    action: string;
    timestamp: Date;
    details?: Record<string, unknown>;
}

// Generic interface
interface EventEmitter<T> {
    on(event: string, handler: (data: T) => void): void;
    off(event: string, handler: (data: T) => void): void;
    emit(event: string, data: T): void;
    once(event: string, handler: (data: T) => void): void;
}

// Interface with index signature
interface Dictionary<T> {
    [key: string]: T;
}

interface UserCache {
    [userId: string]: User | undefined;
    get(id: string): User | undefined;
    set(id: string, user: User): void;
    delete(id: string): boolean;
}

// Class implementing interface
class UserServiceImpl implements UserService {
    private users: Map<UUID, User> = new Map();
    private logger: Logger;
    
    constructor(logger: Logger) {
        this.logger = logger;
    }
    
    async findById(id: UUID): Promise<User | null> {
        this.logger.log(`Finding user by ID: ${id}`);  // Call: Logger.log
        const user = this.users.get(id);
        return user || null;
    }
    
    async findByEmail(email: string): Promise<User | null> {
        this.logger.log(`Finding user by email: ${email}`);
        for (const user of this.users.values()) {
            if (user.email === email) {
                return user;
            }
        }
        return null;
    }
    
    async findAll(options?: FindOptions): Promise<User[]> {
        this.logger.log('Finding all users');
        let users = Array.from(this.users.values());
        
        if (options?.orderBy) {
            users = this.sortUsers(users, options.orderBy, options.order);
        }
        
        if (options?.offset) {
            users = users.slice(options.offset);
        }
        
        if (options?.limit) {
            users = users.slice(0, options.limit);
        }
        
        return users;
    }
    
    async create(data: CreateUserData): Promise<User> {
        const user: User = {
            id: this.generateId(),
            name: data.name,
            email: data.email,
            role: data.role || 'user',
            status: 'pending',
            createdAt: new Date()
        };
        
        this.users.set(user.id, user);
        this.logger.log(`Created user: ${user.id}`);
        return user;
    }
    
    async update(id: UUID, data: UpdateUserData): Promise<User> {
        const existing = this.users.get(id);
        if (!existing) {
            throw new Error(`User not found: ${id}`);
        }
        
        const updated: User = {
            ...existing,
            ...data,
            updatedAt: new Date()
        };
        
        this.users.set(id, updated);
        this.logger.log(`Updated user: ${id}`);
        return updated;
    }
    
    async delete(id: UUID): Promise<boolean> {
        const deleted = this.users.delete(id);
        if (deleted) {
            this.logger.log(`Deleted user: ${id}`);
        }
        return deleted;
    }
    
    private generateId(): UUID {
        return Math.random().toString(36).substring(2);
    }
    
    private sortUsers(users: User[], orderBy: keyof User, order?: 'asc' | 'desc'): User[] {
        return users.sort((a, b) => {
            const aVal = a[orderBy];
            const bVal = b[orderBy];
            const comparison = aVal < bVal ? -1 : aVal > bVal ? 1 : 0;
            return order === 'desc' ? -comparison : comparison;
        });
    }
}

// Class implementing Logger interface
class ConsoleLogger implements Logger {
    private prefix: string;
    
    constructor(prefix: string = '') {
        this.prefix = prefix;
    }
    
    log(message: string): void {
        console.log(`${this.prefix}[LOG] ${message}`);  // Call: console.log
    }
    
    error(message: string, error?: Error): void {
        console.error(`${this.prefix}[ERROR] ${message}`, error);  // Call: console.error
    }
    
    warn(message: string): void {
        console.warn(`${this.prefix}[WARN] ${message}`);  // Call: console.warn
    }
    
    debug(message: string): void {
        console.debug(`${this.prefix}[DEBUG] ${message}`);  // Call: console.debug
    }
}

// Generic event emitter implementation
class TypedEventEmitter<T> implements EventEmitter<T> {
    private handlers: Map<string, Set<(data: T) => void>> = new Map();
    
    on(event: string, handler: (data: T) => void): void {
        if (!this.handlers.has(event)) {
            this.handlers.set(event, new Set());
        }
        this.handlers.get(event)!.add(handler);
    }
    
    off(event: string, handler: (data: T) => void): void {
        this.handlers.get(event)?.delete(handler);
    }
    
    emit(event: string, data: T): void {
        this.handlers.get(event)?.forEach(handler => {
            handler(data);  // Call: handler callback
        });
    }
    
    once(event: string, handler: (data: T) => void): void {
        const wrapper = (data: T) => {
            handler(data);
            this.off(event, wrapper);
        };
        this.on(event, wrapper);
    }
}

export {
    User,
    UserRole,
    UserStatus,
    UserService,
    FindOptions,
    CreateUserData,
    UpdateUserData,
    Logger,
    AuditableUser,
    EventEmitter,
    Dictionary,
    UserServiceImpl,
    ConsoleLogger,
    TypedEventEmitter
};
