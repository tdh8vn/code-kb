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

// Processor display names and colors (keys match backend TreeSitter* names)
const PROCESSOR_DISPLAY: Record<string, { name: string; color: string }> = {
  TreeSitterPython: { name: 'Python', color: 'text-blue-600' },
  TreeSitterJavaScript: { name: 'JavaScript', color: 'text-yellow-600' },
  TreeSitterTypeScript: { name: 'TypeScript', color: 'text-blue-500' },
  TreeSitterJava: { name: 'Java', color: 'text-orange-600' },
  TreeSitterRust: { name: 'Rust', color: 'text-orange-500' },
  TreeSitterGo: { name: 'Go', color: 'text-cyan-600' },
  TreeSitterCpp: { name: 'C++', color: 'text-purple-600' },
  TreeSitterC: { name: 'C', color: 'text-gray-600' },
  TreeSitterCSharp: { name: 'C#', color: 'text-green-600' },
  TreeSitterRuby: { name: 'Ruby', color: 'text-red-600' },
  TreeSitterPhp: { name: 'PHP', color: 'text-indigo-600' },
  TreeSitterSwift: { name: 'Swift', color: 'text-orange-500' },
  TreeSitterKotlin: { name: 'Kotlin', color: 'text-purple-500' },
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
  // Always show files with dynamic_processors since they will be processed
  const visibleChildren = useMemo(() => {
    if (!node.children) return []
    if (showNonIndexable) return node.children
    return node.children.filter((child) => {
      if (child.type === 'folder') return true
      // Show indexable files and files with dynamic processors
      return child.indexable !== false || (child.dynamic_processors && child.dynamic_processors.length > 0)
    })
  }, [node.children, showNonIndexable])

  // Skip non-indexable files if not showing them
  // But always show files with dynamic processors
  const hasDynamicProcessors = node.dynamic_processors && node.dynamic_processors.length > 0
  if (!isFolder && !isIndexable && !showNonIndexable && !hasDynamicProcessors) {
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

    // Files with dynamic processors
    if (node.dynamic_processors && node.dynamic_processors.length > 0) {
      return <FileText className="h-4 w-4 text-purple-500" />
    }

    return <FileText className="h-4 w-4 text-gray-400" />
  }

  const formatSize = (bytes: number): string => {
    if (bytes < 1024) return `${bytes} B`
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  }

  // Determine if file will be processed (by TreeSitter or Dynamic Node Type)
  const willBeProcessed = isIndexable || hasDynamicProcessors

  return (
    <div>
      <div
        className={`flex items-center py-1 px-2 hover:bg-gray-50 cursor-pointer rounded ${
          !willBeProcessed ? 'opacity-50' : ''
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
            willBeProcessed ? (hasDynamicProcessors && !isIndexable ? 'text-purple-700' : 'text-gray-900') : 'text-gray-400'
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

        {/* Processor indicator */}
        {!isFolder && node.processor && (
          <span
            className={`text-xs ml-2 ${
              PROCESSOR_DISPLAY[node.processor]?.color || 'text-gray-500'
            }`}
            title={`Processor: ${node.processor}`}
          >
            [{PROCESSOR_DISPLAY[node.processor]?.name || node.processor}]
          </span>
        )}

        {/* No processor indicator for files without language support */}
        {!isFolder && !node.processor && node.language && (
          <span className="text-xs ml-2 text-amber-600" title="No processor available for this language">
            [no parser]
          </span>
        )}

        {/* File size */}
        {!isFolder && node.size_bytes !== undefined && (
          <span className="text-xs text-gray-400 ml-2">{formatSize(node.size_bytes)}</span>
        )}

        {/* Non-indexable indicator (no language detected) */}
        {!isIndexable && !isFolder && !node.dynamic_processors?.length && (
          <span className="text-xs text-gray-400 ml-2 italic">skipped</span>
        )}

        {/* Dynamic Node Type indicators */}
        {node.dynamic_processors && node.dynamic_processors.length > 0 && (
          <div className="flex items-center gap-1 ml-2">
            {node.dynamic_processors.map((dp) => (
              <span
                key={dp.id}
                className="text-xs px-1.5 py-0.5 rounded bg-purple-100 text-purple-700"
                title={`Dynamic: ${dp.rule_name} → ${dp.target_node_type}`}
              >
                {dp.target_node_type}
              </span>
            ))}
          </div>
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

// Helper to check if value is LanguageStats object or just a number (old format)
function isLanguageStats(value: unknown): value is { files: number; bytes: number; processor?: string } {
  return typeof value === 'object' && value !== null && 'files' in value
}

function StatsCard({ stats }: StatsCardProps) {
  const formatBytes = (bytes: number): string => {
    if (!bytes || isNaN(bytes)) return '0 B'
    if (bytes < 1024) return `${bytes} B`
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  }

  // Get total bytes - handle both old and new field names
  const totalBytes = stats.total_bytes ?? stats.total_size_bytes ?? 0

  // Normalize language stats to handle both old (number) and new (LanguageStats) formats
  const normalizedLanguages = useMemo(() => {
    return Object.entries(stats.by_language).map(([lang, value]) => {
      if (isLanguageStats(value)) {
        return { lang, files: value.files, bytes: value.bytes, processor: value.processor }
      } else {
        // Old format: value is just the file count
        return { lang, files: value as number, bytes: 0, processor: undefined }
      }
    })
  }, [stats.by_language])

  const sortedLanguages = useMemo(() => {
    return normalizedLanguages
      .sort((a, b) => b.files - a.files)
      .slice(0, 8)
  }, [normalizedLanguages])

  // Calculate files with/without processor
  const { withProcessor, withoutProcessor } = useMemo(() => {
    let with_proc = 0
    let without_proc = 0
    normalizedLanguages.forEach((langStats) => {
      if (langStats.processor) {
        with_proc += langStats.files
      } else {
        without_proc += langStats.files
      }
    })
    return { withProcessor: with_proc, withoutProcessor: without_proc }
  }, [normalizedLanguages])

  // Calculate truly skipped files (not processed by any parser)
  // skipped = non_indexable_files - dynamic_node_files
  const actuallySkipped = useMemo(() => {
    const dynamicFiles = stats.dynamic_node_files || 0
    return stats.non_indexable_files - dynamicFiles
  }, [stats.non_indexable_files, stats.dynamic_node_files])

  return (
    <div className="bg-white rounded-lg border border-gray-200 px-3 py-2">
      {/* Compact stats row */}
      <div className="flex items-center justify-between text-xs">
        <div className="flex items-center gap-3">
          <span className="text-gray-500">
            <span className="font-semibold text-gray-900">{stats.total_files}</span> files
          </span>
          <span className="text-gray-300">|</span>
          <span className="text-green-600">
            <span className="font-semibold">{withProcessor}</span> with parser
          </span>
          {withoutProcessor > 0 && (
            <>
              <span className="text-gray-300">|</span>
              <span className="text-amber-600">
                <span className="font-semibold">{withoutProcessor}</span> no parser
              </span>
            </>
          )}
          {stats.dynamic_node_files && stats.dynamic_node_files > 0 && (
            <>
              <span className="text-gray-300">|</span>
              <span className="text-purple-600">
                <span className="font-semibold">{stats.dynamic_node_files}</span> dynamic
              </span>
            </>
          )}
          {actuallySkipped > 0 && (
            <>
              <span className="text-gray-300">|</span>
              <span className="text-gray-400">
                <span className="font-semibold">{actuallySkipped}</span> skipped
              </span>
            </>
          )}
        </div>
        <span className="text-gray-500">{formatBytes(totalBytes)}</span>
      </div>

      {/* Compact language tags */}
      {sortedLanguages.length > 0 && (
        <div className="flex flex-wrap gap-1.5 mt-2 pt-2 border-t border-gray-100">
          {sortedLanguages.map((langStats) => {
            const hasProcessor = !!langStats.processor
            return (
              <span
                key={langStats.lang}
                className={`inline-flex items-center gap-1 text-xs px-1.5 py-0.5 rounded ${
                  LANGUAGE_COLORS[langStats.lang] || 'bg-gray-100 text-gray-600'
                } ${!hasProcessor ? 'ring-1 ring-amber-400' : ''}`}
                title={hasProcessor ? `${langStats.lang}: ${langStats.files} files (${langStats.processor})` : `${langStats.lang}: ${langStats.files} files (no parser)`}
              >
                {LANGUAGE_ICONS[langStats.lang] || langStats.lang.slice(0, 3)}
                <span className="font-medium">{langStats.files}</span>
                {!hasProcessor && <span className="text-amber-600">!</span>}
              </span>
            )
          })}
        </div>
      )}

      {/* Dynamic Node Type tags */}
      {stats.by_dynamic_node_type && Object.keys(stats.by_dynamic_node_type).length > 0 && (
        <div className="flex flex-wrap gap-1.5 mt-2 pt-2 border-t border-gray-100">
          <span className="text-xs text-gray-500 mr-1">Dynamic:</span>
          {Object.entries(stats.by_dynamic_node_type).map(([id, dynStats]) => (
            <span
              key={id}
              className="inline-flex items-center gap-1 text-xs px-1.5 py-0.5 rounded bg-purple-100 text-purple-700"
              title={`${dynStats.rule_name}: ${dynStats.files} files (${dynStats.target_node_type})`}
            >
              {dynStats.target_node_type}
              <span className="font-medium">{dynStats.files}</span>
            </span>
          ))}
        </div>
      )}
    </div>
  )
}

interface IndexPlanViewerProps {
  plan: IndexPlan
  onStartIndexing?: (options?: { incremental?: boolean }) => void
  isStartingIndex?: boolean
  /** Show incremental option (for re-indexing already indexed projects) */
  showIncrementalOption?: boolean
}

export function IndexPlanViewer({ plan, onStartIndexing, isStartingIndex, showIncrementalOption }: IndexPlanViewerProps) {
  const [showNonIndexable, setShowNonIndexable] = useState(false)
  const [incremental, setIncremental] = useState(true) // Default to incremental for re-indexing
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

      {/* Action button with options */}
      {onStartIndexing && (
        <div className="flex items-center justify-between bg-gray-50 rounded-lg p-4">
          {/* Incremental option - only show for re-indexing */}
          {showIncrementalOption && (
            <label className="flex items-center gap-2 text-sm text-gray-700">
              <input
                type="checkbox"
                checked={incremental}
                onChange={(e) => setIncremental(e.target.checked)}
                className="rounded border-gray-300 text-blue-600 focus:ring-blue-500"
              />
              <span>
                <strong>Incremental indexing</strong>
                <span className="text-gray-500 ml-1">
                  - Only process un-enriched entities (faster)
                </span>
              </span>
            </label>
          )}
          {!showIncrementalOption && <div />}
          <Button
            onClick={() => onStartIndexing(showIncrementalOption ? { incremental } : undefined)}
            loading={isStartingIndex}
          >
            {showIncrementalOption ? (incremental ? 'Start Incremental Index' : 'Start Full Re-index') : 'Start Indexing'}
          </Button>
        </div>
      )}
    </div>
  )
}
