import { NavLink, useParams } from 'react-router-dom'
import { cn } from '@/lib/utils'
import {
  LayoutDashboard,
  FolderOpen,
  Upload,
  Settings,
  Search,
  Activity,
  Network,
  ChevronLeft,
  ChevronRight,
} from 'lucide-react'
import { useState } from 'react'

interface SidebarProps {
  className?: string
}

export function Sidebar({ className }: SidebarProps) {
  const { id: projectId } = useParams()
  const [collapsed, setCollapsed] = useState(false)

  const mainNavItems = [
    { to: '/dashboard', icon: LayoutDashboard, label: 'Dashboard' },
  ]

  const projectNavItems = projectId ? [
    { to: `/projects/${projectId}`, icon: FolderOpen, label: 'Overview', end: true },
    { to: `/projects/${projectId}/upload`, icon: Upload, label: 'Upload' },
    { to: `/projects/${projectId}/indexing`, icon: Activity, label: 'Indexing' },
    { to: `/projects/${projectId}/search`, icon: Search, label: 'Search' },
    { to: `/projects/${projectId}/graph`, icon: Network, label: 'Graph' },
    { to: `/projects/${projectId}/settings`, icon: Settings, label: 'Settings' },
  ] : []

  return (
    <aside
      className={cn(
        'flex flex-col bg-gray-50 border-r border-gray-200 transition-all duration-300',
        collapsed ? 'w-16' : 'w-64',
        className
      )}
    >
      {/* Collapse Toggle */}
      <button
        onClick={() => setCollapsed(!collapsed)}
        className="absolute -right-3 top-20 bg-white border border-gray-200 rounded-full p-1 shadow-sm hover:bg-gray-50 z-10"
      >
        {collapsed ? (
          <ChevronRight className="h-4 w-4 text-gray-600" />
        ) : (
          <ChevronLeft className="h-4 w-4 text-gray-600" />
        )}
      </button>

      {/* Navigation */}
      <nav className="flex-1 py-4 space-y-1 overflow-y-auto">
        {/* Main Navigation */}
        <div className="px-3 mb-4">
          {!collapsed && (
            <h3 className="px-2 mb-2 text-xs font-semibold text-gray-500 uppercase tracking-wider">
              Main
            </h3>
          )}
          {mainNavItems.map((item) => (
            <NavLink
              key={item.to}
              to={item.to}
              className={({ isActive }) =>
                cn(
                  'flex items-center gap-3 px-3 py-2 rounded-md text-sm font-medium transition-colors',
                  isActive
                    ? 'bg-blue-100 text-blue-700'
                    : 'text-gray-700 hover:bg-gray-200'
                )
              }
            >
              <item.icon className="h-5 w-5 flex-shrink-0" />
              {!collapsed && <span>{item.label}</span>}
            </NavLink>
          ))}
        </div>

        {/* Project Navigation */}
        {projectId && projectNavItems.length > 0 && (
          <div className="px-3">
            {!collapsed && (
              <h3 className="px-2 mb-2 text-xs font-semibold text-gray-500 uppercase tracking-wider">
                Project
              </h3>
            )}
            {projectNavItems.map((item) => (
              <NavLink
                key={item.to}
                to={item.to}
                end={item.end}
                className={({ isActive }) =>
                  cn(
                    'flex items-center gap-3 px-3 py-2 rounded-md text-sm font-medium transition-colors',
                    isActive
                      ? 'bg-blue-100 text-blue-700'
                      : 'text-gray-700 hover:bg-gray-200'
                  )
                }
              >
                <item.icon className="h-5 w-5 flex-shrink-0" />
                {!collapsed && <span>{item.label}</span>}
              </NavLink>
            ))}
          </div>
        )}
      </nav>
    </aside>
  )
}
