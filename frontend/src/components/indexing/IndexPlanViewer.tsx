import { useState, useMemo } from 'react'
import {
  ChevronRight,
  ChevronDown,
  Folder,
  FolderOpen,
  FileCode,
  FileText,
  Eye,
  EyeOff,
  Info,
} from 'lucide-react'
import type { FileTreeNode, IndexPlan, IndexPlanStats } from '@/types/project'
import { Button } from '@/components/ui'

// Language icons mapping
const LANGUAGE_ICONS: Record<string, string> = {
  python: 'py',
  javascript: 'js',
  typescript: 'ts',
  java: 'java',
  rust: 'rs',
  go: 'go',
  cpp: 'cpp',
  c: 'c',
  csharp: 'cs',
  ruby: 'rb',
  php: 'php',
  swift: 'swift',
  kotlin: 'kt',
}

// Language colors for badges
const LANGUAGE_COLORS: Record<string, string> = {
  python: 'bg-blue-100 text-blue-800',
  javascript: 'bg-yellow-100 text-yellow-800',
  typescript: 'bg-blue-100 text-blue-700',
  java: 'bg-orange-100 text-orange-800',
  rust: 'bg-orange-100 text-orange-700',
  go: 'bg-cyan-100 text-cyan-800',
  cpp: 'bg-purple-100 text-purple-800',
  c: 'bg-gray-100 text-gray-800',
  csharp: 'bg-green-100 text-green-800',
  ruby: 'bg-red-100 text-red-800',
  php: 'bg-indigo-100 text-indigo-800',
}

interface TreeNodeProps {
  node: FileTreeNode
  depth: number
  showNonIndexable: boolean
  expandedPaths: Set<string>
  onToggle: (path: string) => void
}

function TreeNode({ node, depth, showNonIndexable, expandedPaths, onToggle }: TreeNodeProps) {
  const isExpanded = expandedPaths.has(node.path)
  const isFolder = node.type === 'folder'
  const isIndexable = node.indexable !== false

  // Filter children if not showing non-indexable
  const visibleChildren = useMemo(() => {
    if (!node.children) return []
    if (showNonIndexable) return node.children
    return node.children.filter((child) => {
      if (child.type === 'folder') return true
      return child.indexable !== false
    })
  }, [node.children, showNonIndexable])

  // Skip non-indexable files if not showing them
  if (!isFolder && !isIndexable && !showNonIndexable) {
    return null
  }

  const handleToggle = () => {
    if (isFolder) {
      onToggle(node.path)
    }
  }

  const getFileIcon = () => {
    if (isFolder) {
      return isExpanded ? (
        <FolderOpen className="h-4 w-4 text-blue-500" />
      ) : (
        <Folder className="h-4 w-4 text-blue-500" />
      )
    }

    if (node.language) {
      return <FileCode className="h-4 w-4 text-green-600" />
    }

    return <FileText className="h-4 w-4 text-gray-400" />
  }

  const formatSize = (bytes: number): string => {
    if (bytes < 1024) return `${bytes} B`
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  }

  return (
    <div>
      <div
        className={`flex items-center py-1 px-2 hover:bg-gray-50 cursor-pointer rounded ${
          !isIndexable ? 'opacity-50' : ''
        }`}
        style={{ paddingLeft: `${depth * 16 + 8}px` }}
        onClick={handleToggle}
      >
        {/* Expand/collapse icon for folders */}
        <div className="w-4 h-4 flex-shrink-0 mr-1">
          {isFolder && visibleChildren.length > 0 ? (
            isExpanded ? (
              <ChevronDown className="h-4 w-4 text-gray-400" />
            ) : (
              <ChevronRight className="h-4 w-4 text-gray-400" />
            )
          ) : null}
        </div>

        {/* File/folder icon */}
        <span className="mr-2">{getFileIcon()}</span>

        {/* Name */}
        <span
          className={`flex-1 text-sm truncate ${
            isIndexable ? 'text-gray-900' : 'text-gray-400'
          }`}
        >
          {node.name}
        </span>

        {/* Language badge */}
        {node.language && (
          <span
            className={`text-xs px-1.5 py-0.5 rounded ml-2 ${
              LANGUAGE_COLORS[node.language] || 'bg-gray-100 text-gray-600'
            }`}
          >
            {LANGUAGE_ICONS[node.language] || node.language}
          </span>
        )}

        {/* File size */}
        {!isFolder && node.size_bytes !== undefined && (
          <span className="text-xs text-gray-400 ml-2">{formatSize(node.size_bytes)}</span>
        )}

        {/* Non-indexable indicator */}
        {!isIndexable && !isFolder && (
          <span className="text-xs text-gray-400 ml-2 italic">non-indexable</span>
        )}
      </div>

      {/* Children */}
      {isFolder && isExpanded && visibleChildren.length > 0 && (
        <div>
          {visibleChildren.map((child) => (
            <TreeNode
              key={child.path}
              node={child}
              depth={depth + 1}
              showNonIndexable={showNonIndexable}
              expandedPaths={expandedPaths}
              onToggle={onToggle}
            />
          ))}
        </div>
      )}
    </div>
  )
}

interface StatsCardProps {
  stats: IndexPlanStats
}

function StatsCard({ stats }: StatsCardProps) {
  const formatBytes = (bytes: number): string => {
    if (bytes < 1024) return `${bytes} B`
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  }

  const sortedLanguages = useMemo(() => {
    return Object.entries(stats.by_language)
      .sort(([, a], [, b]) => b.files - a.files)
      .slice(0, 8)
  }, [stats.by_language])

  return (
    <div className="bg-white rounded-lg border border-gray-200 p-4">
      <h3 className="text-sm font-medium text-gray-900 mb-3 flex items-center gap-2">
        <Info className="h-4 w-4" />
        Index Plan Summary
      </h3>

      {/* Overview stats */}
      <div className="grid grid-cols-4 gap-4 mb-4">
        <div className="text-center">
          <div className="text-2xl font-bold text-gray-900">{stats.total_files}</div>
          <div className="text-xs text-gray-500">Total Files</div>
        </div>
        <div className="text-center">
          <div className="text-2xl font-bold text-green-600">{stats.indexable_files}</div>
          <div className="text-xs text-gray-500">Indexable</div>
        </div>
        <div className="text-center">
          <div className="text-2xl font-bold text-gray-400">{stats.non_indexable_files}</div>
          <div className="text-xs text-gray-500">Non-indexable</div>
        </div>
        <div className="text-center">
          <div className="text-2xl font-bold text-gray-900">{formatBytes(stats.total_bytes)}</div>
          <div className="text-xs text-gray-500">Total Size</div>
        </div>
      </div>

      {/* Language breakdown */}
      {sortedLanguages.length > 0 && (
        <div>
          <h4 className="text-xs font-medium text-gray-700 mb-2">Languages</h4>
          <div className="space-y-1">
            {sortedLanguages.map(([lang, langStats]) => {
              const percentage = (langStats.files / stats.indexable_files) * 100
              return (
                <div key={lang} className="flex items-center gap-2">
                  <span
                    className={`text-xs px-1.5 py-0.5 rounded w-12 text-center ${
                      LANGUAGE_COLORS[lang] || 'bg-gray-100 text-gray-600'
                    }`}
                  >
                    {LANGUAGE_ICONS[lang] || lang.slice(0, 3)}
                  </span>
                  <div className="flex-1 h-2 bg-gray-100 rounded-full overflow-hidden">
                    <div
                      className="h-full bg-blue-500 rounded-full"
                      style={{ width: `${percentage}%` }}
                    />
                  </div>
                  <span className="text-xs text-gray-600 w-16 text-right">
                    {langStats.files} files
                  </span>
                </div>
              )
            })}
          </div>
        </div>
      )}
    </div>
  )
}

interface IndexPlanViewerProps {
  plan: IndexPlan
  onStartIndexing?: () => void
  isStartingIndex?: boolean
}

export function IndexPlanViewer({ plan, onStartIndexing, isStartingIndex }: IndexPlanViewerProps) {
  const [showNonIndexable, setShowNonIndexable] = useState(false)
  const [expandedPaths, setExpandedPaths] = useState<Set<string>>(() => {
    // Start with root expanded
    return new Set([plan.root.path])
  })

  const handleToggle = (path: string) => {
    setExpandedPaths((prev) => {
      const next = new Set(prev)
      if (next.has(path)) {
        next.delete(path)
      } else {
        next.add(path)
      }
      return next
    })
  }

  const expandAll = () => {
    const allPaths = new Set<string>()
    const collectPaths = (node: FileTreeNode) => {
      if (node.type === 'folder') {
        allPaths.add(node.path)
        node.children?.forEach(collectPaths)
      }
    }
    collectPaths(plan.root)
    setExpandedPaths(allPaths)
  }

  const collapseAll = () => {
    setExpandedPaths(new Set([plan.root.path]))
  }

  return (
    <div className="space-y-4">
      {/* Stats summary */}
      <StatsCard stats={plan.stats} />

      {/* File tree */}
      <div className="bg-white rounded-lg border border-gray-200">
        {/* Toolbar */}
        <div className="flex items-center justify-between px-4 py-3 border-b border-gray-200">
          <h3 className="text-sm font-medium text-gray-900">File Tree</h3>
          <div className="flex items-center gap-2">
            <button
              onClick={() => setShowNonIndexable(!showNonIndexable)}
              className={`flex items-center gap-1 text-xs px-2 py-1 rounded ${
                showNonIndexable
                  ? 'bg-gray-100 text-gray-700'
                  : 'bg-white text-gray-500 hover:bg-gray-50'
              }`}
            >
              {showNonIndexable ? (
                <Eye className="h-3 w-3" />
              ) : (
                <EyeOff className="h-3 w-3" />
              )}
              {showNonIndexable ? 'Showing all' : 'Indexable only'}
            </button>
            <button
              onClick={expandAll}
              className="text-xs px-2 py-1 rounded text-gray-500 hover:bg-gray-50"
            >
              Expand all
            </button>
            <button
              onClick={collapseAll}
              className="text-xs px-2 py-1 rounded text-gray-500 hover:bg-gray-50"
            >
              Collapse all
            </button>
          </div>
        </div>

        {/* Tree content */}
        <div className="max-h-96 overflow-y-auto p-2">
          <TreeNode
            node={plan.root}
            depth={0}
            showNonIndexable={showNonIndexable}
            expandedPaths={expandedPaths}
            onToggle={handleToggle}
          />
        </div>
      </div>

      {/* Action button */}
      {onStartIndexing && (
        <div className="flex justify-end">
          <Button onClick={onStartIndexing} loading={isStartingIndex}>
            Start Indexing
          </Button>
        </div>
      )}
    </div>
  )
}
