import { useState, useMemo } from 'react'
import {
  ChevronRight,
  ChevronDown,
  Folder,
  FolderOpen,
  FileCode,
  FileText,
  CheckCircle,
  XCircle,
  AlertTriangle,
  Eye,
  EyeOff,
} from 'lucide-react'
import type { EnrichmentPlan, EnrichmentFileTreeNode } from '@/types/enrichment'
import type { HighlightState } from './EnrichmentPlanViewer'

interface EnrichmentFileTreeViewProps {
  plan: EnrichmentPlan
  highlightState?: HighlightState
  showSkippedEntities?: boolean
}

const formatCurrency = (amount: number) => {
  if (amount < 0.01 && amount > 0) return '<$0.01'
  return `$${amount.toFixed(2)}`
}

interface TreeNodeProps {
  node: EnrichmentFileTreeNode
  depth: number
  showSkipped: boolean
  expandedPaths: Set<string>
  onToggle: (path: string) => void
}

function TreeNode({ node, depth, showSkipped, expandedPaths, onToggle }: TreeNodeProps) {
  const isExpanded = expandedPaths.has(node.path)
  const isFolder = node.type === 'folder'

  // Filter entities based on showSkipped setting
  const visibleEntities = useMemo(() => {
    if (!node.entities || showSkipped) return node.entities || []
    return node.entities.filter(entity => entity.has_template)
  }, [node.entities, showSkipped])

  // Calculate file statistics
  const entityStats = useMemo(() => {
    if (!node.entities) return { total: 0, withTemplate: 0, skipped: 0, cost: 0 }

    const stats = node.entities.reduce((acc, entity) => {
      acc.total++
      if (entity.has_template) {
        acc.withTemplate++
        acc.cost += entity.estimated_cost || 0
      } else {
        acc.skipped++
      }
      return acc
    }, { total: 0, withTemplate: 0, skipped: 0, cost: 0 })

    return stats
  }, [node.entities])

  const handleToggle = () => {
    if (isFolder) {
      onToggle(node.path)
    }
  }

  return (
    <div>
      {/* File/Folder Header */}
      <div
        className="flex items-center py-2 px-3 hover:bg-gray-50 cursor-pointer rounded"
        style={{ paddingLeft: `${depth * 20 + 12}px` }}
        onClick={handleToggle}
      >
        {/* Expand/Collapse Icon */}
        <div className="w-4 h-4 flex-shrink-0 mr-1">
          {isFolder && (node.children && node.children.length > 0) ? (
            isExpanded ? (
              <ChevronDown className="h-4 w-4 text-gray-400" />
            ) : (
              <ChevronRight className="h-4 w-4 text-gray-400" />
            )
          ) : null}
        </div>

        {/* File/Folder Icon */}
        <span className="mr-2">
          {isFolder ? (
            isExpanded ? (
              <FolderOpen className="h-5 w-5 text-blue-500" />
            ) : (
              <Folder className="h-5 w-5 text-blue-500" />
            )
          ) : node.entities && node.entities.length > 0 ? (
            <FileCode className="h-5 w-5 text-green-600" />
          ) : (
            <FileText className="h-5 w-5 text-gray-400" />
          )}
        </span>

        {/* Name */}
        <span className="flex-1 text-sm font-medium text-gray-900">
          {node.name}
        </span>

        {/* Entity Count */}
        {entityStats.total > 0 && (
          <span className="text-xs text-gray-500 mr-3">
            {entityStats.withTemplate}/{entityStats.total} entities
          </span>
        )}

        {/* Status Indicators */}
        {entityStats.total > 0 && (
          <div className="flex items-center gap-2 mr-3">
            {entityStats.withTemplate > 0 && (
              <div className="flex items-center gap-1 text-green-600">
                <CheckCircle className="h-3 w-3" />
                <span className="text-xs">{entityStats.withTemplate}</span>
              </div>
            )}
            {entityStats.skipped > 0 && showSkipped && (
              <div className="flex items-center gap-1 text-red-600">
                <XCircle className="h-3 w-3" />
                <span className="text-xs">{entityStats.skipped}</span>
              </div>
            )}
            {entityStats.skipped > 0 && !showSkipped && (
              <div className="flex items-center gap-1 text-amber-600">
                <AlertTriangle className="h-3 w-3" />
                <span className="text-xs">{entityStats.skipped}</span>
              </div>
            )}
          </div>
        )}

        {/* Cost */}
        {entityStats.cost > 0 && (
          <span className="text-xs font-medium text-blue-600 mr-3">
            {formatCurrency(entityStats.cost)}
          </span>
        )}

        {/* Language */}
        {node.language && (
          <span className={`text-xs px-1.5 py-0.5 rounded mr-2 ${
            node.language === 'python' ? 'bg-blue-100 text-blue-800' :
            node.language === 'javascript' ? 'bg-yellow-100 text-yellow-800' :
            node.language === 'typescript' ? 'bg-blue-100 text-blue-700' :
            node.language === 'java' ? 'bg-orange-100 text-orange-800' :
            'bg-gray-100 text-gray-600'
          }`}>
            {node.language.slice(0, 3).toUpperCase()}
          </span>
        )}

        {/* Skipped indicator */}
        {entityStats.total === 0 && !isFolder && (
          <span className="text-xs text-gray-400 italic">Skipped</span>
        )}
      </div>

      {/* Expanded Content */}
      {isExpanded && (
        <div>
          {/* Entity Details (for files) */}
          {!isFolder && visibleEntities.length > 0 && (
            <div className="ml-8 mb-2 space-y-1">
              {visibleEntities.map((entity) => (
                <div key={`${entity.type}-${entity.name}`} className="flex items-center py-1 px-3 bg-gray-50 rounded text-sm">
                  <span className="w-2 h-2 rounded-full mr-2 flex-shrink-0" style={{
                    backgroundColor: entity.has_template ? '#10b981' : '#ef4444'
                  }}></span>
                  <span className="flex-1 text-gray-700">
                    {entity.name}
                    <span className="text-xs text-gray-500 ml-1">({entity.type})</span>
                  </span>
                  {entity.template_name && (
                    <span className="text-xs text-blue-600 mr-2">
                      → {entity.template_name}
                    </span>
                  )}
                  {entity.estimated_cost && entity.estimated_cost > 0 && (
                    <span className="text-xs text-gray-500">
                      {formatCurrency(entity.estimated_cost)}
                    </span>
                  )}
                </div>
              ))}
            </div>
          )}

          {/* Child Folders/Files */}
          {node.children?.map((child) => (
            <TreeNode
              key={child.path}
              node={child}
              depth={depth + 1}
              showSkipped={showSkipped}
              expandedPaths={expandedPaths}
              onToggle={onToggle}
            />
          ))}
        </div>
      )}
    </div>
  )
}

export function EnrichmentFileTreeView({ plan, showSkippedEntities = false }: EnrichmentFileTreeViewProps) {
  const [showSkipped, setShowSkipped] = useState(showSkippedEntities)

  // Initialize expandedPaths with safety check for plan.file_tree
  const [expandedPaths, setExpandedPaths] = useState<Set<string>>(() => {
    // Safety check - return empty set if plan or file_tree is undefined
    if (!plan?.file_tree) {
      return new Set<string>()
    }
    // Start with root and first-level folders expanded
    const initial = new Set<string>([plan.file_tree.path])
    if (plan.file_tree.children) {
      plan.file_tree.children.slice(0, 3).forEach(child => {
        if (child.type === 'folder') initial.add(child.path)
      })
    }
    return initial
  })

  // Safety check for plan and file_tree - render fallback after hooks
  if (!plan || !plan.file_tree) {
    return (
      <div className="text-center py-8 text-gray-500">
        No file tree data available
      </div>
    )
  }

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
    const collectPaths = (node: EnrichmentFileTreeNode) => {
      allPaths.add(node.path)
      node.children?.forEach(collectPaths)
    }
    collectPaths(plan.file_tree)
    setExpandedPaths(allPaths)
  }

  const collapseAll = () => {
    setExpandedPaths(new Set([plan.file_tree.path]))
  }

  // Calculate totals
  const totals = useMemo(() => {
    let totalFiles = 0
    let totalEntities = 0
    let totalWithTemplate = 0
    let totalSkipped = 0
    let totalCost = 0

    const calculateTotals = (node: EnrichmentFileTreeNode) => {
      if (node.type === 'file' && node.entities) {
        totalFiles++
        node.entities.forEach(entity => {
          totalEntities++
          if (entity.has_template) {
            totalWithTemplate++
            totalCost += entity.estimated_cost || 0
          } else {
            totalSkipped++
          }
        })
      }
      node.children?.forEach(calculateTotals)
    }

    calculateTotals(plan.file_tree)

    return { totalFiles, totalEntities, totalWithTemplate, totalSkipped, totalCost }
  }, [plan.file_tree])

  return (
    <div className="space-y-4">
      {/* Summary Bar */}
      <div className="bg-white rounded-lg border border-gray-200 p-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-6 text-sm">
            <div className="flex items-center gap-2">
              <FileCode className="h-4 w-4 text-gray-500" />
              <span className="text-gray-700">
                <span className="font-semibold">{totals.totalFiles}</span> files with entities
              </span>
            </div>
            <div className="flex items-center gap-2">
              <CheckCircle className="h-4 w-4 text-green-500" />
              <span className="text-gray-700">
                <span className="font-semibold text-green-600">{totals.totalWithTemplate}</span> with templates
              </span>
            </div>
            {totals.totalSkipped > 0 && (
              <div className="flex items-center gap-2">
                <XCircle className="h-4 w-4 text-red-500" />
                <span className="text-gray-700">
                  <span className="font-semibold text-red-600">{totals.totalSkipped}</span> skipped
                </span>
              </div>
            )}
          </div>
          <div className="text-sm font-medium text-blue-600">
            Total: ${totals.totalCost.toFixed(2)}
          </div>
        </div>
      </div>

      {/* File Tree */}
      <div className="bg-white rounded-lg border border-gray-200">
        {/* Toolbar */}
        <div className="flex items-center justify-between px-4 py-3 border-b border-gray-200">
          <h3 className="text-sm font-medium text-gray-900">File Structure</h3>
          <div className="flex items-center gap-2">
            <button
              onClick={() => setShowSkipped(!showSkipped)}
              className={`flex items-center gap-1 text-xs px-2 py-1 rounded ${
                showSkipped
                  ? 'bg-gray-100 text-gray-700'
                  : 'bg-white text-gray-500 hover:bg-gray-50'
              }`}
            >
              {showSkipped ? (
                <Eye className="h-3 w-3" />
              ) : (
                <EyeOff className="h-3 w-3" />
              )}
              {showSkipped ? 'Show all' : 'Hide skipped'}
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

        {/* Tree Content */}
        <div className="max-h-96 overflow-y-auto p-2">
          <TreeNode
            node={plan.file_tree}
            depth={0}
            showSkipped={showSkipped}
            expandedPaths={expandedPaths}
            onToggle={handleToggle}
          />
        </div>
      </div>
    </div>
  )
}