import { useState, useMemo, useCallback } from 'react'
import {
  ChevronRight,
  ChevronDown,
  Folder,
  FolderOpen,
  FileCode,
  FileText,
  Eye,
  EyeOff,
  Plus,
  Filter,
} from 'lucide-react'
import { minimatch } from 'minimatch'
import type { FileTreeNode, IndexPlan, IndexPlanStats, ParserType, ParserInfo } from '@/types/project'
import type { ProjectRule } from '@/types/project-rule'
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
  lua: 'lua',
  elixir: 'ex',
  haskell: 'hs',
  ocaml: 'ml',
  zig: 'zig',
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
  lua: 'bg-blue-100 text-blue-600',
  elixir: 'bg-purple-100 text-purple-600',
  haskell: 'bg-purple-100 text-purple-700',
  ocaml: 'bg-orange-100 text-orange-600',
  zig: 'bg-amber-100 text-amber-700',
}

// Parser type colors and icons
const PARSER_TYPE_COLORS: Record<ParserType, { bg: string; text: string; icon: string }> = {
  builtin: { bg: 'bg-blue-50', text: 'text-blue-700', icon: '🔵' },
  custom: { bg: 'bg-purple-50', text: 'text-purple-700', icon: '🟣' },
  dynamic: { bg: 'bg-orange-50', text: 'text-orange-700', icon: '🟠' },
  none: { bg: 'bg-gray-50', text: 'text-gray-500', icon: '⚪' },
}

// Find matching custom rule for a file path
function findMatchingCustomRule(
  filePath: string,
  projectRules: ProjectRule[]
): ProjectRule | null {
  for (const rule of projectRules) {
    if (rule.is_enabled && rule.file_pattern) {
      // Normalize paths for matching
      const normalizedPath = filePath.replace(/\\/g, '/')
      if (minimatch(normalizedPath, rule.file_pattern, { matchBase: true })) {
        return rule
      }
    }
  }
  return null
}

// Get parser info for a file node
function getParserInfo(
  node: FileTreeNode,
  projectRules: ProjectRule[]
): ParserInfo {
  // 1. Check built-in (TreeSitter*)
  if (node.processor?.startsWith('TreeSitter')) {
    return {
      type: 'builtin',
      name: node.processor,
    }
  }

  // 2. Check dynamic processors
  if (node.dynamic_processors && node.dynamic_processors.length > 0) {
    const dp = node.dynamic_processors[0]
    return {
      type: 'dynamic',
      name: dp.target_node_type,
      details: {
        ruleName: dp.rule_name,
        ruleType: 'dynamic',
      },
    }
  }

  // 3. Check custom rules (match file path against patterns)
  const matchedRule = findMatchingCustomRule(node.path, projectRules)
  if (matchedRule) {
    return {
      type: 'custom',
      name: matchedRule.rule_name,
      details: {
        ruleId: matchedRule.id,
        filePattern: matchedRule.file_pattern,
        ruleType: matchedRule.rule_type,
      },
    }
  }

  // 4. No parser
  return { type: 'none', name: 'None' }
}

// Generate pattern from file path for rule creation
function generatePatternFromPath(filePath: string): string {
  const ext = filePath.split('.').pop()
  return ext ? `**/*.${ext}` : '**/*'
}

interface TreeNodeProps {
  node: FileTreeNode
  depth: number
  showNonIndexable: boolean
  parserFilter: ParserType | 'all'
  expandedPaths: Set<string>
  projectRules: ProjectRule[]
  onToggle: (path: string) => void
  onAddRule: (filePath: string, pattern: string, language?: string) => void
}

function TreeNode({
  node,
  depth,
  showNonIndexable,
  parserFilter,
  expandedPaths,
  projectRules,
  onToggle,
  onAddRule,
}: TreeNodeProps) {
  const isExpanded = expandedPaths.has(node.path)
  const isFolder = node.type === 'folder'
  const isIndexable = node.indexable !== false

  // Get parser info for this file
  const parserInfo = useMemo(() => {
    if (isFolder) return null
    return getParserInfo(node, projectRules)
  }, [node, projectRules, isFolder])

  // Filter children based on settings
  const visibleChildren = useMemo(() => {
    if (!node.children) return []

    return node.children.filter((child) => {
      if (child.type === 'folder') return true

      const childParserInfo = getParserInfo(child, projectRules)

      // Parser type filter
      if (parserFilter !== 'all' && childParserInfo.type !== parserFilter) {
        return false
      }

      // Show non-indexable filter
      if (!showNonIndexable) {
        // Show files with any parser type except 'none'
        if (childParserInfo.type === 'none' && child.indexable === false) {
          return false
        }
      }

      return true
    })
  }, [node.children, showNonIndexable, parserFilter, projectRules])

  // Skip files based on filters
  if (!isFolder && parserInfo) {
    if (parserFilter !== 'all' && parserInfo.type !== parserFilter) {
      return null
    }
    if (!showNonIndexable && !isIndexable && parserInfo.type === 'none') {
      return null
    }
  }

  const handleToggle = () => {
    if (isFolder) {
      onToggle(node.path)
    }
  }

  const handleAddRule = (e: React.MouseEvent) => {
    e.stopPropagation()
    const pattern = generatePatternFromPath(node.path)
    onAddRule(node.path, pattern, node.language)
  }

  const getFileIcon = () => {
    if (isFolder) {
      return isExpanded ? (
        <FolderOpen className="h-4 w-4 text-blue-500" />
      ) : (
        <Folder className="h-4 w-4 text-blue-500" />
      )
    }

    if (parserInfo?.type === 'builtin') {
      return <FileCode className="h-4 w-4 text-blue-600" />
    }
    if (parserInfo?.type === 'custom') {
      return <FileCode className="h-4 w-4 text-purple-600" />
    }
    if (parserInfo?.type === 'dynamic') {
      return <FileText className="h-4 w-4 text-orange-500" />
    }
    return <FileText className="h-4 w-4 text-gray-400" />
  }

  const formatSize = (bytes: number): string => {
    if (bytes < 1024) return `${bytes} B`
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  }

  // Parser cell content
  const renderParserCell = () => {
    if (isFolder || !parserInfo) return null

    const colors = PARSER_TYPE_COLORS[parserInfo.type]

    if (parserInfo.type === 'none') {
      return (
        <button
          onClick={handleAddRule}
          className="inline-flex items-center gap-1 text-xs px-2 py-0.5 rounded bg-gray-100 text-gray-600 hover:bg-blue-100 hover:text-blue-700 transition-colors"
          title="Click to create a custom rule for this file type"
        >
          <Plus className="h-3 w-3" />
          Add Rule
        </button>
      )
    }

    const tooltipParts = []
    if (parserInfo.type === 'builtin') {
      tooltipParts.push(`Built-in: ${parserInfo.name}`)
    } else if (parserInfo.type === 'custom') {
      tooltipParts.push(`Custom Rule: ${parserInfo.name}`)
      if (parserInfo.details?.filePattern) {
        tooltipParts.push(`Pattern: ${parserInfo.details.filePattern}`)
      }
      if (parserInfo.details?.ruleType) {
        tooltipParts.push(`Type: ${parserInfo.details.ruleType}`)
      }
    } else if (parserInfo.type === 'dynamic') {
      tooltipParts.push(`Dynamic: ${parserInfo.name}`)
      if (parserInfo.details?.ruleName) {
        tooltipParts.push(`Rule: ${parserInfo.details.ruleName}`)
      }
    }

    return (
      <span
        className={`inline-flex items-center gap-1 text-xs px-2 py-0.5 rounded ${colors.bg} ${colors.text}`}
        title={tooltipParts.join('\n')}
      >
        <span>{colors.icon}</span>
        <span className="truncate max-w-[150px]">{parserInfo.name}</span>
        {parserInfo.type !== 'builtin' && (
          <span className="text-[10px] opacity-70">
            ({parserInfo.type === 'custom' ? 'Custom' : 'Dynamic'})
          </span>
        )}
      </span>
    )
  }

  return (
    <div>
      <div
        className={`flex items-center py-1.5 px-2 hover:bg-gray-50 cursor-pointer border-b border-gray-100 ${
          parserInfo?.type === 'none' ? 'opacity-60' : ''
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
        <span className="mr-2 flex-shrink-0">{getFileIcon()}</span>

        {/* Name */}
        <span className="flex-1 text-sm truncate text-gray-900 min-w-0">
          {node.name}
        </span>

        {/* Language badge (only for files) */}
        {!isFolder && node.language && (
          <span
            className={`text-xs px-1.5 py-0.5 rounded mx-2 flex-shrink-0 ${
              LANGUAGE_COLORS[node.language] || 'bg-gray-100 text-gray-600'
            }`}
          >
            {LANGUAGE_ICONS[node.language] || node.language}
          </span>
        )}

        {/* Parser column */}
        <div className="w-48 flex-shrink-0 flex justify-end">
          {renderParserCell()}
        </div>

        {/* File size */}
        {!isFolder && node.size_bytes !== undefined && (
          <span className="text-xs text-gray-400 ml-2 w-16 text-right flex-shrink-0">
            {formatSize(node.size_bytes)}
          </span>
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
              parserFilter={parserFilter}
              expandedPaths={expandedPaths}
              projectRules={projectRules}
              onToggle={onToggle}
              onAddRule={onAddRule}
            />
          ))}
        </div>
      )}
    </div>
  )
}

interface StatsCardProps {
  stats: IndexPlanStats
  parserTypeStats: { builtin: number; custom: number; dynamic: number; none: number }
}

// Helper to check if value is LanguageStats object or just a number (old format)
function isLanguageStats(value: unknown): value is { files: number; bytes: number; processor?: string } {
  return typeof value === 'object' && value !== null && 'files' in value
}

function StatsCard({ stats, parserTypeStats }: StatsCardProps) {
  const formatBytes = (bytes: number): string => {
    if (!bytes || isNaN(bytes)) return '0 B'
    if (bytes < 1024) return `${bytes} B`
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  }

  const totalBytes = stats.total_bytes ?? stats.total_size_bytes ?? 0

  // Normalize language stats
  const normalizedLanguages = useMemo(() => {
    return Object.entries(stats.by_language).map(([lang, value]) => {
      if (isLanguageStats(value)) {
        return { lang, files: value.files, bytes: value.bytes, processor: value.processor }
      } else {
        return { lang, files: value as number, bytes: 0, processor: undefined }
      }
    })
  }, [stats.by_language])

  const sortedLanguages = useMemo(() => {
    return normalizedLanguages.sort((a, b) => b.files - a.files).slice(0, 10)
  }, [normalizedLanguages])

  return (
    <div className="bg-white rounded-lg border border-gray-200 p-4">
      {/* Main stats row */}
      <div className="flex items-center justify-between mb-4">
        <h3 className="text-sm font-medium text-gray-700">Index Plan Summary</h3>
        <span className="text-sm text-gray-500">{formatBytes(totalBytes)} total</span>
      </div>

      {/* Parser type breakdown */}
      <div className="grid grid-cols-5 gap-2 mb-4">
        <div className="text-center p-2 bg-gray-50 rounded">
          <div className="text-2xl font-bold text-gray-900">{stats.total_files}</div>
          <div className="text-xs text-gray-500">Total</div>
        </div>
        <div className="text-center p-2 bg-blue-50 rounded">
          <div className="text-2xl font-bold text-blue-700">{parserTypeStats.builtin}</div>
          <div className="text-xs text-blue-600 flex items-center justify-center gap-1">
            <span>🔵</span> Built-in
          </div>
        </div>
        <div className="text-center p-2 bg-purple-50 rounded">
          <div className="text-2xl font-bold text-purple-700">{parserTypeStats.custom}</div>
          <div className="text-xs text-purple-600 flex items-center justify-center gap-1">
            <span>🟣</span> Custom
          </div>
        </div>
        <div className="text-center p-2 bg-orange-50 rounded">
          <div className="text-2xl font-bold text-orange-700">{parserTypeStats.dynamic}</div>
          <div className="text-xs text-orange-600 flex items-center justify-center gap-1">
            <span>🟠</span> Dynamic
          </div>
        </div>
        <div className="text-center p-2 bg-gray-50 rounded">
          <div className="text-2xl font-bold text-gray-500">{parserTypeStats.none}</div>
          <div className="text-xs text-gray-500 flex items-center justify-center gap-1">
            <span>⚪</span> None
          </div>
        </div>
      </div>

      {/* Language tags */}
      {sortedLanguages.length > 0 && (
        <div className="flex flex-wrap gap-1.5 pt-3 border-t border-gray-100">
          <span className="text-xs text-gray-500 mr-1">By Language:</span>
          {sortedLanguages.map((langStats) => {
            const hasProcessor = !!langStats.processor
            return (
              <span
                key={langStats.lang}
                className={`inline-flex items-center gap-1 text-xs px-1.5 py-0.5 rounded ${
                  LANGUAGE_COLORS[langStats.lang] || 'bg-gray-100 text-gray-600'
                } ${!hasProcessor ? 'ring-1 ring-amber-400' : ''}`}
                title={
                  hasProcessor
                    ? `${langStats.lang}: ${langStats.files} files (${langStats.processor})`
                    : `${langStats.lang}: ${langStats.files} files (no parser)`
                }
              >
                {LANGUAGE_ICONS[langStats.lang] || langStats.lang.slice(0, 3)}
                <span className="font-medium">{langStats.files}</span>
                {!hasProcessor && <span className="text-amber-600">!</span>}
              </span>
            )
          })}
        </div>
      )}
    </div>
  )
}

interface IndexPlanViewerProps {
  plan: IndexPlan
  /** Project rules for custom rule matching */
  projectRules?: ProjectRule[]
  onStartIndexing?: (options?: { incremental?: boolean }) => void
  isStartingIndex?: boolean
  /** Show incremental option (for re-indexing already indexed projects) */
  showIncrementalOption?: boolean
  /** Callback when user wants to add a rule for a file */
  onAddRule?: (filePath: string, pattern: string, language?: string) => void
}

export function IndexPlanViewer({
  plan,
  projectRules = [],
  onStartIndexing,
  isStartingIndex,
  showIncrementalOption,
  onAddRule,
}: IndexPlanViewerProps) {
  const [showNonIndexable, setShowNonIndexable] = useState(true)
  const [parserFilter, setParserFilter] = useState<ParserType | 'all'>('all')
  const [incremental, setIncremental] = useState(true)
  const [expandedPaths, setExpandedPaths] = useState<Set<string>>(() => {
    return new Set([plan.root.path])
  })

  // Calculate parser type stats by traversing the tree
  const parserTypeStats = useMemo(() => {
    const stats = { builtin: 0, custom: 0, dynamic: 0, none: 0 }

    const countFiles = (node: FileTreeNode) => {
      if (node.type === 'file') {
        const info = getParserInfo(node, projectRules)
        stats[info.type]++
      }
      node.children?.forEach(countFiles)
    }

    countFiles(plan.root)
    return stats
  }, [plan.root, projectRules])

  const handleToggle = useCallback((path: string) => {
    setExpandedPaths((prev) => {
      const next = new Set(prev)
      if (next.has(path)) {
        next.delete(path)
      } else {
        next.add(path)
      }
      return next
    })
  }, [])

  const expandAll = useCallback(() => {
    const allPaths = new Set<string>()
    const collectPaths = (node: FileTreeNode) => {
      if (node.type === 'folder') {
        allPaths.add(node.path)
        node.children?.forEach(collectPaths)
      }
    }
    collectPaths(plan.root)
    setExpandedPaths(allPaths)
  }, [plan.root])

  const collapseAll = useCallback(() => {
    setExpandedPaths(new Set([plan.root.path]))
  }, [plan.root.path])

  const handleAddRule = useCallback((filePath: string, pattern: string, language?: string) => {
    onAddRule?.(filePath, pattern, language)
  }, [onAddRule])

  return (
    <div className="space-y-4">
      {/* Stats summary */}
      <StatsCard stats={plan.stats} parserTypeStats={parserTypeStats} />

      {/* File tree */}
      <div className="bg-white rounded-lg border border-gray-200">
        {/* Toolbar */}
        <div className="flex items-center justify-between px-4 py-3 border-b border-gray-200">
          <h3 className="text-sm font-medium text-gray-900">File Tree</h3>
          <div className="flex items-center gap-2">
            {/* Parser filter dropdown */}
            <div className="relative">
              <select
                value={parserFilter}
                onChange={(e) => setParserFilter(e.target.value as ParserType | 'all')}
                className="appearance-none text-xs pl-7 pr-6 py-1 rounded border border-gray-300 bg-white focus:outline-none focus:ring-2 focus:ring-blue-500"
              >
                <option value="all">All Files</option>
                <option value="builtin">🔵 Built-in Only</option>
                <option value="custom">🟣 Custom Only</option>
                <option value="dynamic">🟠 Dynamic Only</option>
                <option value="none">⚪ No Parser</option>
              </select>
              <Filter className="absolute left-2 top-1/2 -translate-y-1/2 h-3 w-3 text-gray-400" />
            </div>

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
              {showNonIndexable ? 'All' : 'Parsed only'}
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
              Collapse
            </button>
          </div>
        </div>

        {/* Column headers */}
        <div className="flex items-center px-4 py-2 bg-gray-50 border-b border-gray-200 text-xs font-medium text-gray-500">
          <div className="flex-1">File</div>
          <div className="w-12 text-center">Lang</div>
          <div className="w-48 text-right">Parser</div>
          <div className="w-16 text-right">Size</div>
        </div>

        {/* Tree content */}
        <div className="max-h-[500px] overflow-y-auto">
          <TreeNode
            node={plan.root}
            depth={0}
            showNonIndexable={showNonIndexable}
            parserFilter={parserFilter}
            expandedPaths={expandedPaths}
            projectRules={projectRules}
            onToggle={handleToggle}
            onAddRule={handleAddRule}
          />
        </div>
      </div>

      {/* Action button with options */}
      {onStartIndexing && (
        <div className="flex items-center justify-between bg-gray-50 rounded-lg p-4">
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
                <span className="text-gray-500 ml-1">- Only process un-enriched entities (faster)</span>
              </span>
            </label>
          )}
          {!showIncrementalOption && <div />}
          <Button
            onClick={() => onStartIndexing(showIncrementalOption ? { incremental } : undefined)}
            loading={isStartingIndex}
          >
            {showIncrementalOption
              ? incremental
                ? 'Start Incremental Index'
                : 'Start Full Re-index'
              : 'Start Indexing'}
          </Button>
        </div>
      )}
    </div>
  )
}
