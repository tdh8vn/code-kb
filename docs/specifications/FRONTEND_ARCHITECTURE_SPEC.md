# Frontend Architecture Specification

**Version**: 1.0
**Date**: 2025-12-02
**Status**: Design
**Authors**: System Architecture Team

---

## TABLE OF CONTENTS

1. [Executive Summary](#1-executive-summary)
2. [Technology Stack](#2-technology-stack)
3. [Project Structure](#3-project-structure)
4. [Component Architecture](#4-component-architecture)
5. [State Management](#5-state-management)
6. [Routing](#6-routing)
7. [API Client](#7-api-client)
8. [Real-time Communication](#8-real-time-communication)
9. [Styling & Theming](#9-styling--theming)
10. [Performance Optimization](#10-performance-optimization)

---

## 1. EXECUTIVE SUMMARY

### 1.1 Overview

The Graph-Code frontend is a **React-based single-page application (SPA)** that provides an intuitive interface for:
- Project management (create, configure, upload, index)
- Code querying and semantic search
- Real-time indexing progress tracking
- Graph visualization and code exploration

### 1.2 Key Design Principles

1. **Component-Based Architecture**: Reusable, composable UI components
2. **Type Safety**: TypeScript throughout the codebase
3. **Performance**: Code splitting, lazy loading, memoization
4. **Real-time Updates**: WebSocket for live progress tracking
5. **Responsive Design**: Mobile-first, works on all devices
6. **Accessibility**: WCAG 2.1 Level AA compliance

---

## 2. TECHNOLOGY STACK

### 2.1 Core Technologies

| Technology | Version | Purpose |
|------------|---------|---------|
| **React** | 18.3+ | UI library |
| **TypeScript** | 5.3+ | Type safety |
| **Vite** | 5.0+ | Build tool & dev server |
| **React Router** | 6.20+ | Client-side routing |
| **TanStack Query** | 5.17+ | Data fetching & caching |
| **Zustand** | 4.4+ | Global state management |
| **Tailwind CSS** | 3.4+ | Utility-first CSS |
| **Radix UI** | 1.1+ | Headless UI components |
| **React Hook Form** | 7.49+ | Form management |
| **Zod** | 3.22+ | Schema validation |

### 2.2 Additional Libraries

| Library | Purpose |
|---------|---------|
| **axios** | HTTP client |
| **ws** | WebSocket client |
| **@monaco-editor/react** | Code editor |
| **react-syntax-highlighter** | Syntax highlighting |
| **cytoscape** | Graph visualization |
| **recharts** | Data visualization |
| **lucide-react** | Icon library |
| **date-fns** | Date utilities |

---

## 3. PROJECT STRUCTURE

```
frontend/
├── public/                    # Static assets
│   ├── favicon.ico
│   └── index.html
│
├── src/
│   ├── main.tsx              # App entry point
│   ├── App.tsx               # Root component
│   │
│   ├── components/           # Reusable components
│   │   ├── ui/               # UI primitives (buttons, inputs, etc.)
│   │   │   ├── Button.tsx
│   │   │   ├── Input.tsx
│   │   │   ├── Modal.tsx
│   │   │   ├── Tooltip.tsx
│   │   │   └── index.ts
│   │   │
│   │   ├── layout/           # Layout components
│   │   │   ├── Header.tsx
│   │   │   ├── Sidebar.tsx
│   │   │   ├── Footer.tsx
│   │   │   └── index.ts
│   │   │
│   │   ├── auth/             # Authentication components
│   │   │   ├── LoginForm.tsx
│   │   │   ├── RegisterForm.tsx
│   │   │   └── ProtectedRoute.tsx
│   │   │
│   │   ├── project/          # Project-related components
│   │   │   ├── ProjectCard.tsx
│   │   │   ├── ProjectList.tsx
│   │   │   ├── CreateProjectModal.tsx
│   │   │   └── ProjectSettings.tsx
│   │   │
│   │   ├── upload/           # Upload components
│   │   │   ├── FileUploader.tsx
│   │   │   ├── GitCloneForm.tsx
│   │   │   └── UploadProgress.tsx
│   │   │
│   │   ├── config/           # Configuration components
│   │   │   ├── SystemOverviewWizard.tsx
│   │   │   ├── FeatureMappingEditor.tsx
│   │   │   └── ConfigurationStepper.tsx
│   │   │
│   │   ├── indexing/         # Indexing components
│   │   │   ├── IndexingProgress.tsx
│   │   │   ├── StageIndicator.tsx
│   │   │   ├── ActivityLog.tsx
│   │   │   └── CostEstimate.tsx
│   │   │
│   │   ├── query/            # Query components
│   │   │   ├── QueryInterface.tsx
│   │   │   ├── SearchBar.tsx
│   │   │   ├── SearchResults.tsx
│   │   │   ├── ResultCard.tsx
│   │   │   └── FilterPanel.tsx
│   │   │
│   │   ├── code/             # Code display components
│   │   │   ├── CodeViewer.tsx
│   │   │   ├── CodeHighlighter.tsx
│   │   │   └── DiffViewer.tsx
│   │   │
│   │   └── graph/            # Graph visualization
│   │       ├── GraphViewer.tsx
│   │       ├── NodeDetails.tsx
│   │       └── RelationshipExplorer.tsx
│   │
│   ├── pages/                # Page components
│   │   ├── auth/
│   │   │   ├── LoginPage.tsx
│   │   │   └── RegisterPage.tsx
│   │   ├── dashboard/
│   │   │   └── DashboardPage.tsx
│   │   ├── project/
│   │   │   ├── ProjectDetailPage.tsx
│   │   │   ├── ProjectConfigPage.tsx
│   │   │   ├── ProjectUploadPage.tsx
│   │   │   └── IndexingProgressPage.tsx
│   │   ├── query/
│   │   │   ├── QueryPage.tsx
│   │   │   └── SearchPage.tsx
│   │   └── settings/
│   │       └── SettingsPage.tsx
│   │
│   ├── hooks/                # Custom React hooks
│   │   ├── useAuth.ts
│   │   ├── useProjects.ts
│   │   ├── useIndexing.ts
│   │   ├── useWebSocket.ts
│   │   ├── useQuery.ts
│   │   ├── useDebounce.ts
│   │   └── useLocalStorage.ts
│   │
│   ├── services/             # API services
│   │   ├── api/
│   │   │   ├── client.ts     # Axios instance
│   │   │   ├── auth.ts       # Auth endpoints
│   │   │   ├── projects.ts   # Project endpoints
│   │   │   ├── upload.ts     # Upload endpoints
│   │   │   ├── indexing.ts   # Indexing endpoints
│   │   │   └── query.ts      # Query endpoints
│   │   │
│   │   └── websocket/
│   │       ├── client.ts     # WebSocket manager
│   │       └── handlers.ts   # Event handlers
│   │
│   ├── store/                # Zustand stores
│   │   ├── authStore.ts
│   │   ├── projectStore.ts
│   │   ├── indexingStore.ts
│   │   └── uiStore.ts
│   │
│   ├── types/                # TypeScript types
│   │   ├── api.ts            # API types
│   │   ├── project.ts        # Project types
│   │   ├── indexing.ts       # Indexing types
│   │   └── query.ts          # Query types
│   │
│   ├── utils/                # Utility functions
│   │   ├── validation.ts     # Form validation
│   │   ├── formatting.ts     # Data formatting
│   │   ├── constants.ts      # App constants
│   │   └── helpers.ts        # Helper functions
│   │
│   ├── styles/               # Global styles
│   │   ├── globals.css       # Global CSS
│   │   └── tailwind.config.js
│   │
│   └── config/               # App configuration
│       ├── env.ts            # Environment variables
│       └── routes.ts         # Route definitions
│
├── tests/                    # Test files
│   ├── unit/
│   ├── integration/
│   └── e2e/
│
├── .env.example              # Environment template
├── .eslintrc.js              # ESLint config
├── .prettierrc               # Prettier config
├── tsconfig.json             # TypeScript config
├── vite.config.ts            # Vite config
└── package.json
```

---

## 4. COMPONENT ARCHITECTURE

### 4.1 Component Hierarchy

```
App
├── AuthProvider
│   ├── LoginPage
│   └── RegisterPage
│
└── ProtectedRoutes
    ├── Layout
    │   ├── Header
    │   ├── Sidebar
    │   └── Footer
    │
    ├── DashboardPage
    │   └── ProjectList
    │       └── ProjectCard[]
    │
    ├── ProjectDetailPage
    │   ├── ProjectHeader
    │   ├── ProjectStats
    │   └── ProjectActions
    │
    ├── ProjectConfigPage
    │   └── ConfigurationWizard
    │       ├── SystemOverviewStep
    │       ├── FeatureMappingStep
    │       └── UploadStep
    │
    ├── IndexingProgressPage
    │   ├── ProgressBar
    │   ├── StageIndicator
    │   ├── StatsDisplay
    │   └── ActivityLog
    │
    ├── QueryPage
    │   ├── SearchBar
    │   ├── FilterPanel
    │   └── SearchResults
    │       └── ResultCard[]
    │
    ├── SettingsPage
    │   └── LLMSettingsPage
    │       ├── ProviderKeyManager
    │       │   ├── ProviderCard[]
    │       │   └── AddProviderModal
    │       └── LLMUsageDashboard
    │           ├── CostOverviewChart
    │           └── UsageBreakdownTable
    │
    └── ProjectLLMConfigPage
        └── TaskModelConfigurator
            ├── TaskModelCard[]
            └── ModelSelectorModal
```

### 4.2 Component Types

#### 4.2.1 Presentational Components

Pure UI components with no business logic:

```typescript
// Example: Button component
interface ButtonProps {
  variant?: 'primary' | 'secondary' | 'danger';
  size?: 'sm' | 'md' | 'lg';
  disabled?: boolean;
  loading?: boolean;
  children: React.ReactNode;
  onClick?: () => void;
}

export const Button: React.FC<ButtonProps> = ({
  variant = 'primary',
  size = 'md',
  disabled = false,
  loading = false,
  children,
  onClick
}) => {
  return (
    <button
      className={cn(
        'btn',
        `btn-${variant}`,
        `btn-${size}`,
        disabled && 'btn-disabled',
        loading && 'btn-loading'
      )}
      disabled={disabled || loading}
      onClick={onClick}
    >
      {loading && <Spinner />}
      {children}
    </button>
  );
};
```

#### 4.2.2 Container Components

Components with business logic and data fetching:

```typescript
// Example: ProjectList container
export const ProjectList: React.FC = () => {
  const { data: projects, isLoading, error } = useProjects();
  const navigate = useNavigate();

  if (isLoading) return <Skeleton count={3} />;
  if (error) return <ErrorMessage error={error} />;

  return (
    <div className="project-list">
      {projects?.map(project => (
        <ProjectCard
          key={project.id}
          project={project}
          onClick={() => navigate(`/projects/${project.id}`)}
        />
      ))}
    </div>
  );
};
```

#### 4.2.3 Layout Components

Components that define page structure:

```typescript
// Example: Layout component
export const Layout: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  return (
    <div className="layout">
      <Header />
      <div className="layout-content">
        <Sidebar />
        <main className="main-content">
          {children}
        </main>
      </div>
      <Footer />
    </div>
  );
};
```

---

## 5. STATE MANAGEMENT

### 5.1 State Architecture

```
┌─────────────────────────────────────────────────────────┐
│                   State Layers                          │
└─────────────────────────────────────────────────────────┘

  Local Component State (useState, useReducer)
           │
           ▼
  Shared UI State (Zustand)
    - Modal state
    - Sidebar collapsed
    - Theme
           │
           ▼
  Server State (TanStack Query)
    - Projects
    - Indexing jobs
    - Query results
           │
           ▼
  WebSocket State (Custom hook)
    - Real-time updates
    - Indexing progress
```

### 5.2 Zustand Store Example

```typescript
// store/authStore.ts
interface AuthState {
  user: User | null;
  token: string | null;
  isAuthenticated: boolean;
  login: (email: string, password: string) => Promise<void>;
  logout: () => void;
  refreshToken: () => Promise<void>;
}

export const useAuthStore = create<AuthState>((set, get) => ({
  user: null,
  token: localStorage.getItem('token'),
  isAuthenticated: !!localStorage.getItem('token'),

  login: async (email, password) => {
    const response = await authApi.login(email, password);
    localStorage.setItem('token', response.token);
    set({
      user: response.user,
      token: response.token,
      isAuthenticated: true
    });
  },

  logout: () => {
    localStorage.removeItem('token');
    set({ user: null, token: null, isAuthenticated: false });
  },

  refreshToken: async () => {
    const refreshToken = localStorage.getItem('refresh_token');
    const response = await authApi.refresh(refreshToken);
    localStorage.setItem('token', response.token);
    set({ token: response.token });
  }
}));
```

### 5.3 TanStack Query Example

```typescript
// hooks/useProjects.ts
export const useProjects = () => {
  return useQuery({
    queryKey: ['projects'],
    queryFn: projectsApi.getAll,
    staleTime: 5 * 60 * 1000, // 5 minutes
    refetchOnWindowFocus: true
  });
};

export const useProject = (projectId: string) => {
  return useQuery({
    queryKey: ['projects', projectId],
    queryFn: () => projectsApi.getById(projectId),
    enabled: !!projectId
  });
};

export const useCreateProject = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: projectsApi.create,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['projects'] });
    }
  });
};
```

---

## 6. ROUTING

### 6.1 Route Configuration

```typescript
// config/routes.ts
export const routes = {
  // Public routes
  login: '/login',
  register: '/register',

  // Protected routes
  dashboard: '/dashboard',

  // Project routes
  projects: '/projects',
  projectDetail: '/projects/:id',
  projectConfig: '/projects/:id/config',
  projectUpload: '/projects/:id/upload',
  projectIndexing: '/projects/:id/indexing',
  projectQuery: '/projects/:id/query',
  projectSearch: '/projects/:id/search',
  projectSettings: '/projects/:id/settings',

  // Settings
  settings: '/settings'
};
```

### 6.2 Router Setup

```typescript
// App.tsx
import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom';

function App() {
  return (
    <BrowserRouter>
      <Routes>
        {/* Public routes */}
        <Route path="/login" element={<LoginPage />} />
        <Route path="/register" element={<RegisterPage />} />

        {/* Protected routes */}
        <Route element={<ProtectedRoute />}>
          <Route path="/dashboard" element={<DashboardPage />} />

          <Route path="/projects/:id" element={<ProjectDetailPage />} />
          <Route path="/projects/:id/config" element={<ProjectConfigPage />} />
          <Route path="/projects/:id/upload" element={<ProjectUploadPage />} />
          <Route path="/projects/:id/indexing" element={<IndexingProgressPage />} />
          <Route path="/projects/:id/query" element={<QueryPage />} />

          <Route path="/settings" element={<SettingsPage />} />
        </Route>

        {/* Default redirect */}
        <Route path="/" element={<Navigate to="/dashboard" replace />} />
        <Route path="*" element={<NotFoundPage />} />
      </Routes>
    </BrowserRouter>
  );
}
```

### 6.3 Protected Route Component

```typescript
// components/auth/ProtectedRoute.tsx
export const ProtectedRoute: React.FC = () => {
  const { isAuthenticated, token } = useAuthStore();
  const location = useLocation();

  if (!isAuthenticated || !token) {
    return <Navigate to="/login" state={{ from: location }} replace />;
  }

  return (
    <Layout>
      <Outlet />
    </Layout>
  );
};
```

---

## 7. API CLIENT

### 7.1 Axios Configuration

```typescript
// services/api/client.ts
import axios, { AxiosInstance, AxiosError } from 'axios';
import { useAuthStore } from '@/store/authStore';

const API_BASE_URL = import.meta.env.VITE_API_URL || 'http://localhost:8080/api';

export const apiClient: AxiosInstance = axios.create({
  baseURL: API_BASE_URL,
  timeout: 30000,
  headers: {
    'Content-Type': 'application/json'
  }
});

// Request interceptor (add auth token)
apiClient.interceptors.request.use(
  (config) => {
    const token = useAuthStore.getState().token;
    if (token) {
      config.headers.Authorization = `Bearer ${token}`;
    }
    return config;
  },
  (error) => Promise.reject(error)
);

// Response interceptor (handle errors, refresh token)
apiClient.interceptors.response.use(
  (response) => response,
  async (error: AxiosError) => {
    const originalRequest = error.config;

    // Handle 401 Unauthorized (token expired)
    if (error.response?.status === 401 && !originalRequest._retry) {
      originalRequest._retry = true;

      try {
        await useAuthStore.getState().refreshToken();
        const newToken = useAuthStore.getState().token;
        originalRequest.headers.Authorization = `Bearer ${newToken}`;
        return apiClient(originalRequest);
      } catch (refreshError) {
        useAuthStore.getState().logout();
        window.location.href = '/login';
        return Promise.reject(refreshError);
      }
    }

    return Promise.reject(error);
  }
);
```

### 7.2 API Service Examples

```typescript
// services/api/projects.ts
import { apiClient } from './client';
import { Project, CreateProjectRequest, UpdateProjectRequest } from '@/types/project';

export const projectsApi = {
  getAll: async (): Promise<Project[]> => {
    const response = await apiClient.get('/projects');
    return response.data.projects;
  },

  getById: async (id: string): Promise<Project> => {
    const response = await apiClient.get(`/projects/${id}`);
    return response.data.project;
  },

  create: async (data: CreateProjectRequest): Promise<Project> => {
    const response = await apiClient.post('/projects', data);
    return response.data.project;
  },

  update: async (id: string, data: UpdateProjectRequest): Promise<Project> => {
    const response = await apiClient.put(`/projects/${id}`, data);
    return response.data.project;
  },

  delete: async (id: string): Promise<void> => {
    await apiClient.delete(`/projects/${id}`);
  },

  updateConfig: async (id: string, config: any): Promise<void> => {
    await apiClient.put(`/projects/${id}/config`, config);
  }
};
```

---

## 8. REAL-TIME COMMUNICATION

### 8.1 WebSocket Manager

```typescript
// services/websocket/client.ts
export class WebSocketManager {
  private ws: WebSocket | null = null;
  private reconnectDelay = 1000;
  private maxReconnectDelay = 30000;
  private reconnectAttempts = 0;
  private eventHandlers: Map<string, Set<Function>> = new Map();

  constructor(
    private projectId: string,
    private token: string
  ) {}

  connect() {
    const url = `${WS_BASE_URL}/ws/projects/${this.projectId}/indexing?token=${this.token}`;
    this.ws = new WebSocket(url);

    this.ws.onopen = () => {
      console.log('WebSocket connected');
      this.reconnectDelay = 1000;
      this.reconnectAttempts = 0;
      this.emit('connected');
    };

    this.ws.onmessage = (event) => {
      const message = JSON.parse(event.data);
      this.handleMessage(message);
    };

    this.ws.onerror = (error) => {
      console.error('WebSocket error:', error);
      this.emit('error', error);
    };

    this.ws.onclose = (event) => {
      console.log('WebSocket closed:', event.code);
      this.emit('disconnected');

      // Don't reconnect if closed normally
      if (event.code === 1000 || event.code === 1008) {
        return;
      }

      // Exponential backoff reconnection
      this.reconnectAttempts++;
      const delay = Math.min(
        this.reconnectDelay * Math.pow(2, this.reconnectAttempts),
        this.maxReconnectDelay
      );

      setTimeout(() => this.connect(), delay);
    };
  }

  private handleMessage(message: WebSocketMessage) {
    const handlers = this.eventHandlers.get(message.event);
    if (handlers) {
      handlers.forEach(handler => handler(message.data));
    }
  }

  on(event: string, handler: Function) {
    if (!this.eventHandlers.has(event)) {
      this.eventHandlers.set(event, new Set());
    }
    this.eventHandlers.get(event)!.add(handler);
  }

  off(event: string, handler: Function) {
    const handlers = this.eventHandlers.get(event);
    if (handlers) {
      handlers.delete(handler);
    }
  }

  private emit(event: string, data?: any) {
    const handlers = this.eventHandlers.get(event);
    if (handlers) {
      handlers.forEach(handler => handler(data));
    }
  }

  disconnect() {
    if (this.ws) {
      this.ws.close(1000, 'Client disconnecting');
    }
  }
}
```

### 8.2 WebSocket Hook

```typescript
// hooks/useWebSocket.ts
export const useWebSocket = (projectId: string) => {
  const { token } = useAuthStore();
  const [isConnected, setIsConnected] = useState(false);
  const [lastMessage, setLastMessage] = useState<WebSocketMessage | null>(null);
  const wsRef = useRef<WebSocketManager | null>(null);

  useEffect(() => {
    if (!projectId || !token) return;

    const ws = new WebSocketManager(projectId, token);
    wsRef.current = ws;

    ws.on('connected', () => setIsConnected(true));
    ws.on('disconnected', () => setIsConnected(false));
    ws.on('indexing.progress', (data) => setLastMessage({ event: 'indexing.progress', data }));
    ws.on('indexing.completed', (data) => setLastMessage({ event: 'indexing.completed', data }));
    ws.on('indexing.failed', (data) => setLastMessage({ event: 'indexing.failed', data }));

    ws.connect();

    return () => {
      ws.disconnect();
    };
  }, [projectId, token]);

  const subscribe = useCallback((event: string, handler: Function) => {
    wsRef.current?.on(event, handler);
  }, []);

  const unsubscribe = useCallback((event: string, handler: Function) => {
    wsRef.current?.off(event, handler);
  }, []);

  return {
    isConnected,
    lastMessage,
    subscribe,
    unsubscribe
  };
};
```

---

## 9. STYLING & THEMING

### 9.1 Tailwind Configuration

```typescript
// tailwind.config.js
module.exports = {
  content: ['./index.html', './src/**/*.{js,ts,jsx,tsx}'],
  theme: {
    extend: {
      colors: {
        primary: {
          50: '#f0f9ff',
          100: '#e0f2fe',
          500: '#0ea5e9',
          600: '#0284c7',
          700: '#0369a1',
        },
        secondary: {
          50: '#f8fafc',
          500: '#64748b',
          700: '#334155',
        },
        success: '#10b981',
        warning: '#f59e0b',
        error: '#ef4444',
      },
      fontFamily: {
        sans: ['Inter', 'sans-serif'],
        mono: ['Fira Code', 'monospace'],
      },
    },
  },
  plugins: [
    require('@tailwindcss/forms'),
    require('@tailwindcss/typography'),
  ],
};
```

### 9.2 Theme Context

```typescript
// contexts/ThemeContext.tsx
type Theme = 'light' | 'dark';

interface ThemeContextValue {
  theme: Theme;
  toggleTheme: () => void;
}

export const ThemeContext = createContext<ThemeContextValue | undefined>(undefined);

export const ThemeProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const [theme, setTheme] = useState<Theme>(() => {
    return (localStorage.getItem('theme') as Theme) || 'light';
  });

  useEffect(() => {
    document.documentElement.classList.toggle('dark', theme === 'dark');
    localStorage.setItem('theme', theme);
  }, [theme]);

  const toggleTheme = () => {
    setTheme(prev => prev === 'light' ? 'dark' : 'light');
  };

  return (
    <ThemeContext.Provider value={{ theme, toggleTheme }}>
      {children}
    </ThemeContext.Provider>
  );
};

export const useTheme = () => {
  const context = useContext(ThemeContext);
  if (!context) throw new Error('useTheme must be used within ThemeProvider');
  return context;
};
```

---

## 10. PERFORMANCE OPTIMIZATION

### 10.1 Code Splitting

```typescript
// Lazy load page components
const DashboardPage = lazy(() => import('@/pages/dashboard/DashboardPage'));
const QueryPage = lazy(() => import('@/pages/query/QueryPage'));
const IndexingProgressPage = lazy(() => import('@/pages/project/IndexingProgressPage'));

function App() {
  return (
    <Suspense fallback={<PageLoader />}>
      <Routes>
        <Route path="/dashboard" element={<DashboardPage />} />
        <Route path="/projects/:id/query" element={<QueryPage />} />
        <Route path="/projects/:id/indexing" element={<IndexingProgressPage />} />
      </Routes>
    </Suspense>
  );
}
```

### 10.2 Memoization

```typescript
// Memoize expensive computations
const MemoizedSearchResults = memo(({ results }: { results: SearchResult[] }) => {
  return (
    <div className="results">
      {results.map(result => (
        <ResultCard key={result.node_id} result={result} />
      ))}
    </div>
  );
}, (prevProps, nextProps) => {
  // Custom comparison
  return prevProps.results === nextProps.results;
});

// Memoize callback functions
const ProjectCard = ({ project }: { project: Project }) => {
  const navigate = useNavigate();

  const handleClick = useCallback(() => {
    navigate(`/projects/${project.id}`);
  }, [project.id, navigate]);

  return <div onClick={handleClick}>...</div>;
};
```

### 10.3 Virtual Scrolling

```typescript
// For large lists (e.g., 1000+ search results)
import { useVirtualizer } from '@tanstack/react-virtual';

const VirtualizedResults = ({ results }: { results: SearchResult[] }) => {
  const parentRef = useRef<HTMLDivElement>(null);

  const virtualizer = useVirtualizer({
    count: results.length,
    getScrollElement: () => parentRef.current,
    estimateSize: () => 120, // Estimated item height
    overscan: 5,
  });

  return (
    <div ref={parentRef} className="h-[600px] overflow-auto">
      <div style={{ height: `${virtualizer.getTotalSize()}px` }}>
        {virtualizer.getVirtualItems().map(virtualItem => (
          <div
            key={virtualItem.key}
            style={{
              position: 'absolute',
              top: 0,
              left: 0,
              width: '100%',
              height: `${virtualItem.size}px`,
              transform: `translateY(${virtualItem.start}px)`,
            }}
          >
            <ResultCard result={results[virtualItem.index]} />
          </div>
        ))}
      </div>
    </div>
  );
};
```

---

## 11. TESTING STRATEGY

### 11.1 Unit Tests (Vitest)

```typescript
// tests/unit/components/Button.test.tsx
import { render, screen, fireEvent } from '@testing-library/react';
import { Button } from '@/components/ui/Button';

describe('Button', () => {
  it('renders with children', () => {
    render(<Button>Click me</Button>);
    expect(screen.getByText('Click me')).toBeInTheDocument();
  });

  it('calls onClick when clicked', () => {
    const onClick = vi.fn();
    render(<Button onClick={onClick}>Click me</Button>);
    fireEvent.click(screen.getByText('Click me'));
    expect(onClick).toHaveBeenCalledTimes(1);
  });

  it('is disabled when disabled prop is true', () => {
    render(<Button disabled>Click me</Button>);
    expect(screen.getByText('Click me')).toBeDisabled();
  });
});
```

### 11.2 Integration Tests

```typescript
// tests/integration/ProjectList.test.tsx
import { render, screen, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { ProjectList } from '@/components/project/ProjectList';
import { projectsApi } from '@/services/api/projects';

vi.mock('@/services/api/projects');

describe('ProjectList Integration', () => {
  it('fetches and displays projects', async () => {
    const mockProjects = [
      { id: '1', name: 'Project 1', status: 'ready' },
      { id: '2', name: 'Project 2', status: 'indexing' },
    ];

    vi.mocked(projectsApi.getAll).mockResolvedValue(mockProjects);

    const queryClient = new QueryClient();
    render(
      <QueryClientProvider client={queryClient}>
        <ProjectList />
      </QueryClientProvider>
    );

    await waitFor(() => {
      expect(screen.getByText('Project 1')).toBeInTheDocument();
      expect(screen.getByText('Project 2')).toBeInTheDocument();
    });
  });
});
```

### 11.3 E2E Tests (Cypress)

```typescript
// cypress/e2e/project-creation.cy.ts
describe('Project Creation Flow', () => {
  beforeEach(() => {
    cy.login('user@example.com', 'password123');
    cy.visit('/dashboard');
  });

  it('creates a new project successfully', () => {
    // Click "New Project" button
    cy.get('[data-testid="new-project-btn"]').click();

    // Fill project form
    cy.get('input[name="name"]').type('My Test Project');
    cy.get('textarea[name="description"]').type('Test description');

    // Submit form
    cy.get('button[type="submit"]').click();

    // Verify redirect to project page
    cy.url().should('include', '/projects/');
    cy.contains('My Test Project').should('be.visible');
  });

  it('shows validation errors for invalid input', () => {
    cy.get('[data-testid="new-project-btn"]').click();

    // Submit empty form
    cy.get('button[type="submit"]').click();

    // Check for validation errors
    cy.contains('Project name is required').should('be.visible');
  });
});
```

---

## 12. BUILD & DEPLOYMENT

### 12.1 Vite Build Configuration

```typescript
// vite.config.ts
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import path from 'path';

export default defineConfig({
  plugins: [react()],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
    },
  },
  build: {
    outDir: 'dist',
    sourcemap: true,
    rollupOptions: {
      output: {
        manualChunks: {
          'react-vendor': ['react', 'react-dom', 'react-router-dom'],
          'query-vendor': ['@tanstack/react-query'],
          'editor': ['@monaco-editor/react'],
          'graph': ['cytoscape'],
        },
      },
    },
  },
  server: {
    port: 3000,
    proxy: {
      '/api': {
        target: 'http://localhost:8080',
        changeOrigin: true,
      },
      '/ws': {
        target: 'ws://localhost:8080',
        ws: true,
      },
    },
  },
});
```

### 12.2 Docker Build

```dockerfile
# Dockerfile
FROM node:20-alpine AS build

WORKDIR /app

COPY package*.json ./
RUN npm ci

COPY . .
RUN npm run build

# Production stage
FROM nginx:alpine

COPY --from=build /app/dist /usr/share/nginx/html
COPY nginx.conf /etc/nginx/nginx.conf

EXPOSE 80

CMD ["nginx", "-g", "daemon off;"]
```

### 12.3 Environment Variables

```bash
# .env.example
VITE_API_URL=http://localhost:8080/api
VITE_WS_URL=ws://localhost:8080/ws
VITE_APP_NAME=Graph-Code
VITE_APP_VERSION=1.0.0
```

---

## 13. LLM CONFIGURATION UI

### 13.1 Overview

The LLM Configuration UI allows users to:
- Manage API keys for multiple LLM providers (OpenRouter, Google, OpenAI, Anthropic, Ollama, Azure OpenAI)
- Configure per-task model selection for each project
- Monitor LLM usage and costs

**Supported Providers:**
| Provider | ID | Description | API Key Required |
|----------|-----|-------------|------------------|
| OpenRouter | `openrouter` | Unified gateway to 100+ models | Yes |
| Google | `google` | Gemini models | Yes |
| OpenAI | `openai` | GPT-4o, GPT-4o-mini, o1, etc. | Yes |
| Anthropic | `anthropic` | Claude 3.5 Sonnet, Claude 3 Opus | Yes |
| Ollama | `ollama` | Local models (Llama, Mistral) | No (self-hosted) |
| Azure OpenAI | `azure_openai` | Azure-hosted OpenAI models | Yes |

### 13.2 TypeScript Types

```typescript
// types/llm.ts

export type LLMProvider =
  | 'openrouter'
  | 'google'
  | 'openai'
  | 'anthropic'
  | 'ollama'
  | 'azure_openai';

export type TaskType =
  | 'enrichment_class'
  | 'enrichment_method'
  | 'enrichment_module'
  | 'cypher_generation'
  | 'system_prompt_generation'
  | 'feature_suggestion'
  | 'rule_suggestion';

export interface UserLLMProvider {
  id: string;
  provider: LLMProvider;
  keyName: string;
  baseUrl?: string;
  organizationId?: string;
  isActive: boolean;
  isDefault: boolean;
  lastUsedAt?: string;
  totalRequests: number;
  totalCostUsd: number;
  createdAt: string;
}

export interface TaskModelConfig {
  id: string;
  projectId: string;
  taskType: TaskType;
  provider: LLMProvider;
  modelId: string;
  fallbackProvider?: LLMProvider;
  fallbackModelId?: string;
  temperature: number;
  maxTokens: number;
  topP: number;
  isActive: boolean;
}

export interface AvailableModel {
  id: string;
  provider: LLMProvider;
  modelId: string;
  displayName: string;
  contextLength: number;
  supportsJsonMode: boolean;
  supportsFunctionCalling: boolean;
  supportsVision: boolean;
  inputPricePer1m?: number;
  outputPricePer1m?: number;
  recommendedFor: TaskType[];
}

export interface LLMUsageStats {
  projectId: string;
  totalCostUsd: number;
  totalTokens: number;
  totalRequests: number;
  byProvider: Record<LLMProvider, ProviderUsage>;
  byTaskType: Record<TaskType, TaskUsage>;
  byModel: ModelUsage[];
}

export interface ProviderUsage {
  costUsd: number;
  tokens: number;
  requests: number;
}

export interface TaskUsage {
  costUsd: number;
  tokens: number;
  requests: number;
  avgLatencyMs: number;
}

export interface ModelUsage {
  modelId: string;
  provider: LLMProvider;
  costUsd: number;
  tokens: number;
  requests: number;
}
```

### 13.3 API Services

```typescript
// services/api/llm.ts
import { apiClient } from './client';
import {
  LLMProvider,
  UserLLMProvider,
  TaskModelConfig,
  AvailableModel,
  LLMUsageStats,
  TaskType,
} from '@/types/llm';

// ============================================
// User LLM Provider Management
// ============================================

export const llmProvidersApi = {
  // Get all configured providers for current user
  getAll: async (): Promise<UserLLMProvider[]> => {
    const response = await apiClient.get('/user/llm-providers');
    return response.data.providers;
  },

  // Add a new provider configuration
  create: async (data: {
    provider: LLMProvider;
    apiKey?: string;
    keyName: string;
    baseUrl?: string;
    organizationId?: string;
  }): Promise<UserLLMProvider> => {
    const response = await apiClient.post('/user/llm-providers', data);
    return response.data.provider;
  },

  // Update a provider configuration
  update: async (
    id: string,
    data: { keyName?: string; baseUrl?: string; isActive?: boolean; isDefault?: boolean }
  ): Promise<UserLLMProvider> => {
    const response = await apiClient.put(`/user/llm-providers/${id}`, data);
    return response.data.provider;
  },

  // Delete a provider configuration
  delete: async (id: string): Promise<void> => {
    await apiClient.delete(`/user/llm-providers/${id}`);
  },

  // Validate an API key without saving
  validate: async (provider: LLMProvider, apiKey: string): Promise<{ valid: boolean; error?: string }> => {
    const response = await apiClient.post('/user/llm-providers/validate', { provider, apiKey });
    return response.data;
  },
};

// ============================================
// Task Model Configuration (Per-Project)
// ============================================

export const taskModelConfigApi = {
  // Get all task model configs for a project
  getAll: async (projectId: string): Promise<TaskModelConfig[]> => {
    const response = await apiClient.get(`/projects/${projectId}/task-models`);
    return response.data.configs;
  },

  // Get effective config for a specific task (includes defaults)
  getEffective: async (projectId: string, taskType: TaskType): Promise<TaskModelConfig> => {
    const response = await apiClient.get(`/projects/${projectId}/task-models/${taskType}`);
    return response.data.config;
  },

  // Update config for a specific task
  update: async (
    projectId: string,
    taskType: TaskType,
    data: {
      provider: LLMProvider;
      modelId: string;
      fallbackProvider?: LLMProvider;
      fallbackModelId?: string;
      temperature?: number;
      maxTokens?: number;
      topP?: number;
    }
  ): Promise<TaskModelConfig> => {
    const response = await apiClient.put(`/projects/${projectId}/task-models/${taskType}`, data);
    return response.data.config;
  },

  // Reset to default (delete custom config)
  resetToDefault: async (projectId: string, taskType: TaskType): Promise<void> => {
    await apiClient.delete(`/projects/${projectId}/task-models/${taskType}`);
  },
};

// ============================================
// Available Models Registry
// ============================================

export const modelsApi = {
  // Get all available models (optionally filtered by provider)
  getAll: async (provider?: LLMProvider): Promise<AvailableModel[]> => {
    const params = provider ? { provider } : {};
    const response = await apiClient.get('/llm/models', { params });
    return response.data.models;
  },

  // Get models grouped by provider
  getGrouped: async (): Promise<Record<LLMProvider, AvailableModel[]>> => {
    const response = await apiClient.get('/llm/models', { params: { grouped: true } });
    return response.data.providers;
  },

  // Get recommended models for a task type
  getRecommended: async (taskType: TaskType): Promise<AvailableModel[]> => {
    const response = await apiClient.get('/llm/models', { params: { recommendedFor: taskType } });
    return response.data.models;
  },
};

// ============================================
// LLM Usage & Cost Tracking
// ============================================

export const llmUsageApi = {
  // Get usage stats for a project
  getProjectUsage: async (
    projectId: string,
    period?: 'day' | 'week' | 'month' | 'all'
  ): Promise<LLMUsageStats> => {
    const response = await apiClient.get(`/projects/${projectId}/llm-usage`, {
      params: { period: period || 'month' },
    });
    return response.data;
  },

  // Get usage stats for current user (all projects)
  getUserUsage: async (period?: 'day' | 'week' | 'month' | 'all'): Promise<LLMUsageStats> => {
    const response = await apiClient.get('/user/llm-usage', {
      params: { period: period || 'month' },
    });
    return response.data;
  },
};
```

### 13.4 React Query Hooks

```typescript
// hooks/useLLMConfig.ts
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { llmProvidersApi, taskModelConfigApi, modelsApi, llmUsageApi } from '@/services/api/llm';
import { LLMProvider, TaskType } from '@/types/llm';

// Provider hooks
export const useLLMProviders = () => {
  return useQuery({
    queryKey: ['llm-providers'],
    queryFn: llmProvidersApi.getAll,
  });
};

export const useAddLLMProvider = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: llmProvidersApi.create,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['llm-providers'] });
    },
  });
};

export const useDeleteLLMProvider = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: llmProvidersApi.delete,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['llm-providers'] });
    },
  });
};

export const useValidateLLMKey = () => {
  return useMutation({
    mutationFn: ({ provider, apiKey }: { provider: LLMProvider; apiKey: string }) =>
      llmProvidersApi.validate(provider, apiKey),
  });
};

// Task model config hooks
export const useTaskModelConfigs = (projectId: string) => {
  return useQuery({
    queryKey: ['task-model-configs', projectId],
    queryFn: () => taskModelConfigApi.getAll(projectId),
    enabled: !!projectId,
  });
};

export const useUpdateTaskModelConfig = (projectId: string) => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ taskType, data }: { taskType: TaskType; data: any }) =>
      taskModelConfigApi.update(projectId, taskType, data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['task-model-configs', projectId] });
    },
  });
};

// Models hooks
export const useAvailableModels = (provider?: LLMProvider) => {
  return useQuery({
    queryKey: ['available-models', provider],
    queryFn: () => modelsApi.getAll(provider),
  });
};

export const useModelsGrouped = () => {
  return useQuery({
    queryKey: ['available-models-grouped'],
    queryFn: modelsApi.getGrouped,
  });
};

// Usage hooks
export const useProjectLLMUsage = (projectId: string, period?: 'day' | 'week' | 'month' | 'all') => {
  return useQuery({
    queryKey: ['llm-usage', 'project', projectId, period],
    queryFn: () => llmUsageApi.getProjectUsage(projectId, period),
    enabled: !!projectId,
  });
};

export const useUserLLMUsage = (period?: 'day' | 'week' | 'month' | 'all') => {
  return useQuery({
    queryKey: ['llm-usage', 'user', period],
    queryFn: () => llmUsageApi.getUserUsage(period),
  });
};
```

### 13.5 Provider Key Management UI

```typescript
// components/settings/ProviderKeyManager.tsx
import React, { useState } from 'react';
import { useLLMProviders, useAddLLMProvider, useDeleteLLMProvider } from '@/hooks/useLLMConfig';
import { LLMProvider, UserLLMProvider } from '@/types/llm';
import { Button, Modal, Input, Select, Badge } from '@/components/ui';

const PROVIDER_INFO: Record<LLMProvider, { name: string; description: string; requiresKey: boolean }> = {
  openrouter: { name: 'OpenRouter', description: 'Unified gateway to 100+ models', requiresKey: true },
  google: { name: 'Google AI', description: 'Gemini models', requiresKey: true },
  openai: { name: 'OpenAI', description: 'GPT-4o, GPT-4o-mini, o1', requiresKey: true },
  anthropic: { name: 'Anthropic', description: 'Claude 3.5 Sonnet, Claude 3 Opus', requiresKey: true },
  ollama: { name: 'Ollama', description: 'Local models (no API key)', requiresKey: false },
  azure_openai: { name: 'Azure OpenAI', description: 'Azure-hosted OpenAI', requiresKey: true },
};

export const ProviderKeyManager: React.FC = () => {
  const { data: providers, isLoading } = useLLMProviders();
  const [showAddModal, setShowAddModal] = useState(false);

  if (isLoading) return <Skeleton count={3} />;

  return (
    <div className="space-y-4">
      <div className="flex justify-between items-center">
        <h2 className="text-xl font-semibold">LLM Provider API Keys</h2>
        <Button onClick={() => setShowAddModal(true)}>Add Provider</Button>
      </div>

      <p className="text-gray-600">
        Configure API keys for different LLM providers. You can use multiple providers
        and select the best one for each task.
      </p>

      <div className="grid gap-4 md:grid-cols-2">
        {providers?.map((provider) => (
          <ProviderCard key={provider.id} provider={provider} />
        ))}
      </div>

      {showAddModal && (
        <AddProviderModal onClose={() => setShowAddModal(false)} />
      )}
    </div>
  );
};

// Provider Card Component
const ProviderCard: React.FC<{ provider: UserLLMProvider }> = ({ provider }) => {
  const deleteProvider = useDeleteLLMProvider();
  const info = PROVIDER_INFO[provider.provider];

  return (
    <div className="border rounded-lg p-4 bg-white shadow-sm">
      <div className="flex justify-between items-start">
        <div>
          <div className="flex items-center gap-2">
            <h3 className="font-medium">{info.name}</h3>
            {provider.isDefault && <Badge variant="primary">Default</Badge>}
            <Badge variant={provider.isActive ? 'success' : 'secondary'}>
              {provider.isActive ? 'Active' : 'Inactive'}
            </Badge>
          </div>
          <p className="text-sm text-gray-500">{provider.keyName}</p>
        </div>
        <Button
          variant="danger"
          size="sm"
          onClick={() => deleteProvider.mutate(provider.id)}
          loading={deleteProvider.isPending}
        >
          Delete
        </Button>
      </div>

      <div className="mt-3 text-sm text-gray-600 space-y-1">
        <p>Requests: {provider.totalRequests.toLocaleString()}</p>
        <p>Total Cost: ${provider.totalCostUsd.toFixed(2)}</p>
        {provider.lastUsedAt && (
          <p>Last Used: {new Date(provider.lastUsedAt).toLocaleDateString()}</p>
        )}
      </div>
    </div>
  );
};

// Add Provider Modal
const AddProviderModal: React.FC<{ onClose: () => void }> = ({ onClose }) => {
  const [provider, setProvider] = useState<LLMProvider>('openrouter');
  const [apiKey, setApiKey] = useState('');
  const [keyName, setKeyName] = useState('Default');
  const [baseUrl, setBaseUrl] = useState('');

  const addProvider = useAddLLMProvider();
  const info = PROVIDER_INFO[provider];

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    await addProvider.mutateAsync({
      provider,
      apiKey: info.requiresKey ? apiKey : undefined,
      keyName,
      baseUrl: baseUrl || undefined,
    });
    onClose();
  };

  return (
    <Modal title="Add LLM Provider" onClose={onClose}>
      <form onSubmit={handleSubmit} className="space-y-4">
        <Select
          label="Provider"
          value={provider}
          onChange={(e) => setProvider(e.target.value as LLMProvider)}
        >
          {Object.entries(PROVIDER_INFO).map(([key, info]) => (
            <option key={key} value={key}>
              {info.name} - {info.description}
            </option>
          ))}
        </Select>

        <Input
          label="Key Name"
          value={keyName}
          onChange={(e) => setKeyName(e.target.value)}
          placeholder="e.g., Production, Development"
        />

        {info.requiresKey && (
          <Input
            label="API Key"
            type="password"
            value={apiKey}
            onChange={(e) => setApiKey(e.target.value)}
            required
            placeholder="sk-..."
          />
        )}

        {provider === 'ollama' && (
          <Input
            label="Base URL"
            value={baseUrl}
            onChange={(e) => setBaseUrl(e.target.value)}
            placeholder="http://localhost:11434"
          />
        )}

        <div className="flex justify-end gap-2">
          <Button variant="secondary" onClick={onClose}>Cancel</Button>
          <Button type="submit" loading={addProvider.isPending}>Add Provider</Button>
        </div>
      </form>
    </Modal>
  );
};
```

### 13.6 Task Model Configuration UI

```typescript
// components/project/TaskModelConfigurator.tsx
import React, { useState } from 'react';
import { useTaskModelConfigs, useUpdateTaskModelConfig, useModelsGrouped } from '@/hooks/useLLMConfig';
import { TaskType, LLMProvider, TaskModelConfig, AvailableModel } from '@/types/llm';
import { Button, Modal, Select, Slider, Badge } from '@/components/ui';

const TASK_INFO: Record<TaskType, { name: string; description: string; recommended: string }> = {
  enrichment_class: {
    name: 'Class Enrichment',
    description: 'AI analysis of class purpose, patterns, and architecture',
    recommended: 'claude-3.5-sonnet (high quality)',
  },
  enrichment_method: {
    name: 'Method Enrichment',
    description: 'AI analysis of method logic and behavior',
    recommended: 'gpt-4o-mini (fast, cost-effective)',
  },
  enrichment_module: {
    name: 'Module Enrichment',
    description: 'AI analysis of module responsibilities',
    recommended: 'claude-3.5-sonnet',
  },
  cypher_generation: {
    name: 'Cypher Query Generation',
    description: 'Natural language to Cypher query translation',
    recommended: 'gpt-4o (best for code)',
  },
  system_prompt_generation: {
    name: 'System Prompt Generation',
    description: 'Auto-generate project system prompts',
    recommended: 'claude-3.5-sonnet',
  },
  feature_suggestion: {
    name: 'Feature Suggestion',
    description: 'AI-powered feature suggestions',
    recommended: 'gpt-4o-mini',
  },
  rule_suggestion: {
    name: 'Enrichment Rule Suggestion',
    description: 'AI-powered enrichment rule suggestions',
    recommended: 'gpt-4o-mini',
  },
};

interface Props {
  projectId: string;
}

export const TaskModelConfigurator: React.FC<Props> = ({ projectId }) => {
  const { data: configs, isLoading } = useTaskModelConfigs(projectId);
  const { data: modelsGrouped } = useModelsGrouped();
  const [editingTask, setEditingTask] = useState<TaskType | null>(null);

  if (isLoading) return <Skeleton count={7} />;

  const getConfigForTask = (taskType: TaskType): TaskModelConfig | undefined => {
    return configs?.find((c) => c.taskType === taskType);
  };

  return (
    <div className="space-y-4">
      <div>
        <h2 className="text-xl font-semibold">Task Model Configuration</h2>
        <p className="text-gray-600">
          Configure which LLM provider and model to use for each task type.
          If not configured, system defaults will be used.
        </p>
      </div>

      <div className="grid gap-4">
        {Object.entries(TASK_INFO).map(([taskType, info]) => (
          <TaskModelCard
            key={taskType}
            taskType={taskType as TaskType}
            info={info}
            config={getConfigForTask(taskType as TaskType)}
            onEdit={() => setEditingTask(taskType as TaskType)}
          />
        ))}
      </div>

      {editingTask && modelsGrouped && (
        <TaskModelEditModal
          projectId={projectId}
          taskType={editingTask}
          currentConfig={getConfigForTask(editingTask)}
          modelsGrouped={modelsGrouped}
          onClose={() => setEditingTask(null)}
        />
      )}
    </div>
  );
};

// Task Model Card
const TaskModelCard: React.FC<{
  taskType: TaskType;
  info: { name: string; description: string; recommended: string };
  config?: TaskModelConfig;
  onEdit: () => void;
}> = ({ taskType, info, config, onEdit }) => {
  return (
    <div className="border rounded-lg p-4 bg-white shadow-sm">
      <div className="flex justify-between items-start">
        <div>
          <h3 className="font-medium">{info.name}</h3>
          <p className="text-sm text-gray-500">{info.description}</p>
        </div>
        <Button variant="secondary" size="sm" onClick={onEdit}>
          Configure
        </Button>
      </div>

      <div className="mt-3">
        {config ? (
          <div className="flex items-center gap-2 text-sm">
            <Badge variant="primary">{config.provider}</Badge>
            <span className="font-mono text-gray-700">{config.modelId}</span>
            {config.fallbackModelId && (
              <>
                <span className="text-gray-400">→</span>
                <span className="text-gray-500">{config.fallbackModelId}</span>
              </>
            )}
          </div>
        ) : (
          <p className="text-sm text-gray-400">
            Using default: {info.recommended}
          </p>
        )}
      </div>
    </div>
  );
};

// Edit Modal
const TaskModelEditModal: React.FC<{
  projectId: string;
  taskType: TaskType;
  currentConfig?: TaskModelConfig;
  modelsGrouped: Record<LLMProvider, AvailableModel[]>;
  onClose: () => void;
}> = ({ projectId, taskType, currentConfig, modelsGrouped, onClose }) => {
  const [provider, setProvider] = useState<LLMProvider>(currentConfig?.provider || 'openrouter');
  const [modelId, setModelId] = useState(currentConfig?.modelId || '');
  const [fallbackProvider, setFallbackProvider] = useState<LLMProvider | undefined>(
    currentConfig?.fallbackProvider
  );
  const [fallbackModelId, setFallbackModelId] = useState(currentConfig?.fallbackModelId || '');
  const [temperature, setTemperature] = useState(currentConfig?.temperature || 0.1);
  const [maxTokens, setMaxTokens] = useState(currentConfig?.maxTokens || 4096);

  const updateConfig = useUpdateTaskModelConfig(projectId);
  const info = TASK_INFO[taskType];

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    await updateConfig.mutateAsync({
      taskType,
      data: {
        provider,
        modelId,
        fallbackProvider,
        fallbackModelId: fallbackModelId || undefined,
        temperature,
        maxTokens,
      },
    });
    onClose();
  };

  return (
    <Modal title={`Configure ${info.name}`} onClose={onClose} size="lg">
      <form onSubmit={handleSubmit} className="space-y-4">
        {/* Primary Model */}
        <div className="grid md:grid-cols-2 gap-4">
          <Select
            label="Provider"
            value={provider}
            onChange={(e) => {
              setProvider(e.target.value as LLMProvider);
              setModelId(''); // Reset model when provider changes
            }}
          >
            {Object.keys(modelsGrouped).map((p) => (
              <option key={p} value={p}>{p}</option>
            ))}
          </Select>

          <Select
            label="Model"
            value={modelId}
            onChange={(e) => setModelId(e.target.value)}
            required
          >
            <option value="">Select a model</option>
            {modelsGrouped[provider]?.map((model) => (
              <option key={model.modelId} value={model.modelId}>
                {model.displayName} (${model.inputPricePer1m?.toFixed(2) || 'free'}/1M)
              </option>
            ))}
          </Select>
        </div>

        {/* Fallback Model */}
        <div className="grid md:grid-cols-2 gap-4">
          <Select
            label="Fallback Provider (optional)"
            value={fallbackProvider || ''}
            onChange={(e) => {
              setFallbackProvider(e.target.value as LLMProvider || undefined);
              setFallbackModelId('');
            }}
          >
            <option value="">No fallback</option>
            {Object.keys(modelsGrouped).map((p) => (
              <option key={p} value={p}>{p}</option>
            ))}
          </Select>

          {fallbackProvider && (
            <Select
              label="Fallback Model"
              value={fallbackModelId}
              onChange={(e) => setFallbackModelId(e.target.value)}
            >
              <option value="">Select a model</option>
              {modelsGrouped[fallbackProvider]?.map((model) => (
                <option key={model.modelId} value={model.modelId}>
                  {model.displayName}
                </option>
              ))}
            </Select>
          )}
        </div>

        {/* Generation Parameters */}
        <div className="grid md:grid-cols-2 gap-4">
          <div>
            <label className="block text-sm font-medium mb-1">
              Temperature: {temperature}
            </label>
            <Slider
              min={0}
              max={2}
              step={0.05}
              value={temperature}
              onChange={setTemperature}
            />
            <p className="text-xs text-gray-500">Lower = more deterministic</p>
          </div>

          <div>
            <label className="block text-sm font-medium mb-1">
              Max Tokens: {maxTokens}
            </label>
            <Slider
              min={256}
              max={8192}
              step={256}
              value={maxTokens}
              onChange={setMaxTokens}
            />
          </div>
        </div>

        <div className="flex justify-end gap-2 pt-4">
          <Button variant="secondary" onClick={onClose}>Cancel</Button>
          <Button type="submit" loading={updateConfig.isPending}>Save Configuration</Button>
        </div>
      </form>
    </Modal>
  );
};
```

### 13.7 LLM Usage Dashboard

```typescript
// components/settings/LLMUsageDashboard.tsx
import React, { useState } from 'react';
import { useUserLLMUsage, useProjectLLMUsage } from '@/hooks/useLLMConfig';
import { LLMUsageStats, LLMProvider, TaskType } from '@/types/llm';
import { Select, Card } from '@/components/ui';

type Period = 'day' | 'week' | 'month' | 'all';

export const LLMUsageDashboard: React.FC<{ projectId?: string }> = ({ projectId }) => {
  const [period, setPeriod] = useState<Period>('month');

  const { data: usage, isLoading } = projectId
    ? useProjectLLMUsage(projectId, period)
    : useUserLLMUsage(period);

  if (isLoading) return <Skeleton count={4} />;
  if (!usage) return <p>No usage data available</p>;

  return (
    <div className="space-y-6">
      <div className="flex justify-between items-center">
        <h2 className="text-xl font-semibold">LLM Usage & Costs</h2>
        <Select
          value={period}
          onChange={(e) => setPeriod(e.target.value as Period)}
        >
          <option value="day">Last 24 hours</option>
          <option value="week">Last 7 days</option>
          <option value="month">Last 30 days</option>
          <option value="all">All time</option>
        </Select>
      </div>

      {/* Summary Cards */}
      <div className="grid md:grid-cols-3 gap-4">
        <Card>
          <h3 className="text-sm text-gray-500">Total Cost</h3>
          <p className="text-2xl font-bold">${usage.totalCostUsd.toFixed(2)}</p>
        </Card>
        <Card>
          <h3 className="text-sm text-gray-500">Total Tokens</h3>
          <p className="text-2xl font-bold">{usage.totalTokens.toLocaleString()}</p>
        </Card>
        <Card>
          <h3 className="text-sm text-gray-500">Total Requests</h3>
          <p className="text-2xl font-bold">{usage.totalRequests.toLocaleString()}</p>
        </Card>
      </div>

      {/* Breakdown by Provider */}
      <div>
        <h3 className="font-medium mb-2">By Provider</h3>
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b">
              <th className="text-left py-2">Provider</th>
              <th className="text-right">Cost</th>
              <th className="text-right">Tokens</th>
              <th className="text-right">Requests</th>
            </tr>
          </thead>
          <tbody>
            {Object.entries(usage.byProvider).map(([provider, data]) => (
              <tr key={provider} className="border-b">
                <td className="py-2">{provider}</td>
                <td className="text-right">${data.costUsd.toFixed(2)}</td>
                <td className="text-right">{data.tokens.toLocaleString()}</td>
                <td className="text-right">{data.requests}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {/* Breakdown by Task Type */}
      <div>
        <h3 className="font-medium mb-2">By Task Type</h3>
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b">
              <th className="text-left py-2">Task</th>
              <th className="text-right">Cost</th>
              <th className="text-right">Requests</th>
              <th className="text-right">Avg Latency</th>
            </tr>
          </thead>
          <tbody>
            {Object.entries(usage.byTaskType).map(([task, data]) => (
              <tr key={task} className="border-b">
                <td className="py-2">{task.replace(/_/g, ' ')}</td>
                <td className="text-right">${data.costUsd.toFixed(2)}</td>
                <td className="text-right">{data.requests}</td>
                <td className="text-right">{data.avgLatencyMs.toFixed(0)}ms</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {/* Top Models */}
      <div>
        <h3 className="font-medium mb-2">Top Models by Cost</h3>
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b">
              <th className="text-left py-2">Model</th>
              <th className="text-left">Provider</th>
              <th className="text-right">Cost</th>
              <th className="text-right">Requests</th>
            </tr>
          </thead>
          <tbody>
            {usage.byModel
              .sort((a, b) => b.costUsd - a.costUsd)
              .slice(0, 5)
              .map((model) => (
                <tr key={model.modelId} className="border-b">
                  <td className="py-2 font-mono text-xs">{model.modelId}</td>
                  <td>{model.provider}</td>
                  <td className="text-right">${model.costUsd.toFixed(2)}</td>
                  <td className="text-right">{model.requests}</td>
                </tr>
              ))}
          </tbody>
        </table>
      </div>
    </div>
  );
};
```

### 13.8 Routing Updates

Add the following routes to the routing configuration:

```typescript
// Add to routes configuration
{
  path: '/settings',
  element: <SettingsLayout />,
  children: [
    { path: 'llm', element: <LLMSettingsPage /> },
    { path: 'llm/usage', element: <LLMUsageDashboard /> },
  ]
},
{
  path: '/projects/:projectId/llm-config',
  element: <ProjectLLMConfigPage />
}
```

### 13.9 State Store for LLM Settings

```typescript
// stores/llmSettingsStore.ts
import { create } from 'zustand';
import { LLMProvider } from '@/types/llm';

interface LLMSettingsState {
  // Selected provider for model filtering
  selectedProvider: LLMProvider | null;
  setSelectedProvider: (provider: LLMProvider | null) => void;

  // Cache for available models
  modelsCache: Map<LLMProvider, AvailableModel[]>;
  setModelsCache: (provider: LLMProvider, models: AvailableModel[]) => void;
}

export const useLLMSettingsStore = create<LLMSettingsState>((set) => ({
  selectedProvider: null,
  setSelectedProvider: (provider) => set({ selectedProvider: provider }),

  modelsCache: new Map(),
  setModelsCache: (provider, models) =>
    set((state) => ({
      modelsCache: new Map(state.modelsCache).set(provider, models),
    })),
}));
```

---

**END OF SPECIFICATION**
