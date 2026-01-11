// File Tree Preview component for Index Plan page
// Displays file tree with parser info and highlighting support

import { useState, useMemo, useCallback, memo, useEffect } from 'react'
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
  Search,
} from 'lucide-react'
import { minimatch } from 'minimatch'
import type { FileTreeNode, IndexPlan, ParserType, ParserInfo } from '@/types/project'
import type { ProjectRule } from '@/types/project-rule'
import type { DynamicNodeType } from '@/types/dynamic-node-type'
import { getLanguageIcon, getLanguageColorClasses } from '@/constants/language'
import { CoverageStats, type ParserTypeStats } from './CoverageStats'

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
    return { type: 'builtin', name: node.processor }
  }

  // 2. Check dynamic processors
  if (node.dynamic_processors && node.dynamic_processors.length > 0) {
    const dp = node.dynamic_processors[0]
    return {
      type: 'dynamic',
      name: dp.target_node_type,
      details: { ruleName: dp.rule_name, ruleType: 'dynamic' },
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

// Check if file matches highlight patterns
function isFileHighlighted(filePath: string, highlightPatterns: string[] | null): boolean {
  if (!highlightPatterns || highlightPatterns.length === 0) return false
  const normalizedPath = filePath.replace(/\\/g, '/')
  return highlightPatterns.some(pattern =>
    minimatch(normalizedPath, pattern, { matchBase: true })
  )
}

interface TreeNodeProps {
  node: FileTreeNode
  depth: number
  showNonIndexable: boolean
  parserFilter: ParserType | 'all'
  searchQuery: string
  expandedPaths: Set<string>
  projectRules: ProjectRule[]
  highlightPatterns: string[] | null
  highlightType: 'custom' | 'dynamic' | null
  onToggle: (path: string) => void
  onAddRule: (filePath: string, pattern: string, language?: string) => void
}

const TreeNode = memo(function TreeNode({
  node,
  depth,
  showNonIndexable,
  parserFilter,
  searchQuery,
  expandedPaths,
  projectRules,
  highlightPatterns,
  highlightType,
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

  // Check if this file is highlighted
  const isHighlighted = useMemo(() => {
    if (isFolder) return false
    return isFileHighlighted(node.path, highlightPatterns)
  }, [node.path, highlightPatterns, isFolder])

  // Filter children based on settings
  const visibleChildren = useMemo(() => {
    if (!node.children) return []

    return node.children.filter((child) => {
      // Search filter
      if (searchQuery) {
        const matchesSearch = child.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
          child.path.toLowerCase().includes(searchQuery.toLowerCase())
        if (child.type === 'file' && !matchesSearch) return false
      }

      if (child.type === 'folder') return true

      const childParserInfo = getParserInfo(child, projectRules)

      // Parser type filter
      if (parserFilter !== 'all' && childParserInfo.type !== parserFilter) {
        return false
      }

      // Show non-indexable filter
      if (!showNonIndexable) {
        if (childParserInfo.type === 'none' && child.indexable === false) {
          return false
        }
      }

      return true
    })
  }, [node.children, showNonIndexable, parserFilter, searchQuery, projectRules])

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

  // Render parser cell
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
        <span className="truncate max-w-[120px]">{parserInfo.name}</span>
      </span>
    )
  }

  // Get highlight style
  const getRowStyle = () => {
    if (!isHighlighted) return ''
    if (highlightType === 'custom') {
      return 'bg-purple-50 border-l-2 border-purple-400'
    }
    if (highlightType === 'dynamic') {
      return 'bg-orange-50 border-l-2 border-orange-400'
    }
    return 'bg-yellow-50 border-l-2 border-yellow-400'
  }

  return (
    <div>
      <div
        className={`flex items-center py-1.5 px-2 hover:bg-gray-50 cursor-pointer border-b border-gray-100 ${
          parserInfo?.type === 'none' ? 'opacity-60' : ''
        } ${getRowStyle()}`}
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
        <span className={`flex-1 text-sm truncate min-w-0 ${isHighlighted ? 'font-medium' : 'text-gray-900'}`}>
          {node.name}
        </span>

        {/* Language badge (only for files) */}
        {!isFolder && node.language && (
          <span
            className={`text-xs px-1.5 py-0.5 rounded mx-2 flex-shrink-0 ${getLanguageColorClasses(node.language)}`}
          >
            {getLanguageIcon(node.language)}
          </span>
        )}

        {/* Parser column */}
        <div className="w-40 flex-shrink-0 flex justify-end">
          {renderParserCell()}
        </div>

        {/* File size */}
        {!isFolder && node.size_bytes !== undefined && (
          <span className="text-xs text-gray-400 ml-2 w-14 text-right flex-shrink-0">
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
              searchQuery={searchQuery}
              expandedPaths={expandedPaths}
              projectRules={projectRules}
              highlightPatterns={highlightPatterns}
              highlightType={highlightType}
              onToggle={onToggle}
              onAddRule={onAddRule}
            />
          ))}
        </div>
      )}
    </div>
  )
})

export interface FileTreePreviewProps {
  plan: IndexPlan
  projectRules: ProjectRule[]
  dynamicNodeTypes?: DynamicNodeType[]
  /** Patterns to highlight in the tree */
  highlightPatterns: string[] | null
  /** Type of highlight (for styling) */
  highlightType?: 'custom' | 'dynamic' | null
  /** Count of matched files for highlight info */
  highlightMatchCount?: number
  /** Callback when user wants to add a rule for a file */
  onAddRule: (filePath: string, pattern: string, language?: string) => void
}

export function FileTreePreview({
  plan,
  projectRules,
  highlightPatterns,
  highlightType = null,
  highlightMatchCount,
  onAddRule,
}: FileTreePreviewProps) {
  const [showNonIndexable, setShowNonIndexable] = useState(true)
  const [parserFilter, setParserFilter] = useState<ParserType | 'all'>('all')
  const [searchQuery, setSearchQuery] = useState('')
  const [expandedPaths, setExpandedPaths] = useState<Set<string>>(() => {
    return new Set([plan.root.path])
  })

  // Auto-expand folders containing highlighted files
  useEffect(() => {
    if (!highlightPatterns || highlightPatterns.length === 0) return

    const foldersToExpand = new Set<string>()

    // Find all folders containing matching files
    const findMatchingFolders = (node: FileTreeNode, parentPaths: string[]) => {
      if (node.type === 'file') {
        const normalizedPath = node.path.replace(/\\/g, '/')
        const matches = highlightPatterns.some(pattern =>
          minimatch(normalizedPath, pattern, { matchBase: true })
        )
        if (matches) {
          // Add all parent folders to the set
          parentPaths.forEach(p => foldersToExpand.add(p))
        }
      }

      if (node.type === 'folder' && node.children) {
        const newParentPaths = [...parentPaths, node.path]
        node.children.forEach(child => findMatchingFolders(child, newParentPaths))
      }
    }

    findMatchingFolders(plan.root, [])

    if (foldersToExpand.size > 0) {
      setExpandedPaths(prev => {
        const next = new Set(prev)
        foldersToExpand.forEach(p => next.add(p))
        return next
      })
    }
  }, [highlightPatterns, plan.root])

  // Calculate parser type stats by traversing the tree
  const parserTypeStats = useMemo(() => {
    const stats: ParserTypeStats = { builtin: 0, custom: 0, dynamic: 0, none: 0 }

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

  const handleFilterByType = useCallback((type: ParserType | 'all') => {
    setParserFilter(type)
  }, [])

  return (
    <div className="flex flex-col h-full">
      {/* Stats summary */}
      <CoverageStats
        stats={plan.stats}
        parserTypeStats={parserTypeStats}
        onFilterByType={handleFilterByType}
        activeFilter={parserFilter}
      />

      {/* File tree */}
      <div className="flex-1 mt-4 bg-white rounded-lg border border-gray-200 flex flex-col min-h-0">
        {/* Toolbar */}
        <div className="flex items-center justify-between px-4 py-3 border-b border-gray-200">
          <h3 className="text-sm font-medium text-gray-900">File Tree</h3>
          <div className="flex items-center gap-2">
            {/* Search */}
            <div className="relative">
              <Search className="absolute left-2 top-1/2 -translate-y-1/2 h-3 w-3 text-gray-400" />
              <input
                type="text"
                placeholder="Search files..."
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                className="text-xs pl-7 pr-2 py-1 rounded border border-gray-300 w-32 focus:outline-none focus:ring-1 focus:ring-blue-500"
              />
            </div>

            {/* Parser filter dropdown */}
            <div className="relative">
              <select
                value={parserFilter}
                onChange={(e) => setParserFilter(e.target.value as ParserType | 'all')}
                className="appearance-none text-xs pl-7 pr-6 py-1 rounded border border-gray-300 bg-white focus:outline-none focus:ring-1 focus:ring-blue-500"
              >
                <option value="all">All Files</option>
                <option value="builtin">🔵 Built-in</option>
                <option value="custom">🟣 Custom</option>
                <option value="dynamic">🟠 Dynamic</option>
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
              title={showNonIndexable ? 'Showing all files' : 'Showing only parsed files'}
            >
              {showNonIndexable ? (
                <Eye className="h-3 w-3" />
              ) : (
                <EyeOff className="h-3 w-3" />
              )}
            </button>

            <button
              onClick={expandAll}
              className="text-xs px-2 py-1 rounded text-gray-500 hover:bg-gray-50"
            >
              Expand
            </button>
            <button
              onClick={collapseAll}
              className="text-xs px-2 py-1 rounded text-gray-500 hover:bg-gray-50"
            >
              Collapse
            </button>
          </div>
        </div>

        {/* Highlight info bar */}
        {highlightPatterns && highlightPatterns.length > 0 && (
          <div className={`px-4 py-2 text-xs flex items-center gap-2 ${
            highlightType === 'custom' ? 'bg-purple-50 text-purple-700' :
            highlightType === 'dynamic' ? 'bg-orange-50 text-orange-700' :
            'bg-yellow-50 text-yellow-700'
          }`}>
            <span className="font-medium">
              {highlightMatchCount !== undefined ? `${highlightMatchCount} files matched` : 'Highlighting matches'}
            </span>
            <span className="text-opacity-70">
              Pattern: {highlightPatterns.join(', ')}
            </span>
          </div>
        )}

        {/* Column headers */}
        <div className="flex items-center px-4 py-2 bg-gray-50 border-b border-gray-200 text-xs font-medium text-gray-500">
          <div className="flex-1">File</div>
          <div className="w-12 text-center">Lang</div>
          <div className="w-40 text-right">Parser</div>
          <div className="w-14 text-right">Size</div>
        </div>

        {/* Tree content */}
        <div className="flex-1 overflow-y-auto">
          <TreeNode
            node={plan.root}
            depth={0}
            showNonIndexable={showNonIndexable}
            parserFilter={parserFilter}
            searchQuery={searchQuery}
            expandedPaths={expandedPaths}
            projectRules={projectRules}
            highlightPatterns={highlightPatterns}
            highlightType={highlightType}
            onToggle={handleToggle}
            onAddRule={onAddRule}
          />
        </div>
      </div>
    </div>
  )
}
