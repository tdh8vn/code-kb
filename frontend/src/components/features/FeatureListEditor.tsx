// P9-009: FeatureListEditor - Bulk import features from indented text
import { useState, useMemo, useCallback } from 'react'
import {
  AlertCircle,
  CheckCircle2,
  ChevronRight,
  ChevronDown,
  Upload,
  Trash2,
  Eye,
} from 'lucide-react'
import { Button } from '@/components/ui/Button'
import type {
  BulkImportFeaturesRequest,
  BulkImportFeaturesResponse,
  FeatureCriticality,
} from '@/types/feature'
import { getCriticalityColor } from '@/types/feature'

// Parsed feature for preview
interface ParsedFeaturePreview {
  code: string
  name: string
  description: string
  criticality: FeatureCriticality
  depth: number
  parentCode?: string
  lineNumber: number
}

// Parse error for preview
interface ParseError {
  line: number
  message: string
  content: string
}

// Parse result
interface ParseResult {
  features: ParsedFeaturePreview[]
  errors: ParseError[]
}

interface FeatureListEditorProps {
  onImport: (request: BulkImportFeaturesRequest) => Promise<BulkImportFeaturesResponse>
  onImportComplete?: () => void
  existingFeaturesCount?: number
}

const EXAMPLE_TEXT = `# Example feature list (lines starting with # are comments)
AUTH - Authentication | All authentication features | critical
  LOGIN - User Login | Login functionality | high
  REGISTER - Registration | User registration | medium
  PASSWORD - Password Management | Password reset and change | medium
PAYMENT - Payment Processing | Payment features | critical
  CHECKOUT - Checkout | Checkout flow | high
  SUBSCRIPTION - Subscriptions | Recurring payments | medium
NOTIFICATION - Notifications | User notifications | medium
  EMAIL - Email Notifications | Send emails | low
  PUSH - Push Notifications | Mobile push | low`

const INDENT_SIZE = 2

// Client-side parser for live preview
function parseFeatureText(text: string): ParseResult {
  const features: ParsedFeaturePreview[] = []
  const errors: ParseError[] = []
  const parentStack: Array<{ code: string; depth: number }> = []

  const lines = text.split('\n')

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    const lineNum = i + 1

    // Skip empty lines
    if (line.trim() === '') continue

    // Skip comment lines
    if (line.trim().startsWith('#') || line.trim().startsWith('//')) continue

    // Calculate indent level
    const leadingSpaces = line.length - line.trimStart().length
    const depth = Math.floor(leadingSpaces / INDENT_SIZE)

    // Check for invalid indentation
    if (leadingSpaces % INDENT_SIZE !== 0) {
      errors.push({
        line: lineNum,
        message: `Invalid indentation: ${leadingSpaces} spaces (should be multiple of ${INDENT_SIZE})`,
        content: line,
      })
      continue
    }

    const content = line.trim()

    // Parse: CODE - Name | Description | criticality
    const parts = content.split('|').map((s) => s.trim())
    const firstPart = parts[0]

    // Parse CODE - Name
    const separatorIdx = firstPart.indexOf(' - ')
    let code: string
    let name: string

    if (separatorIdx > -1) {
      code = firstPart.substring(0, separatorIdx).trim().toUpperCase()
      name = firstPart.substring(separatorIdx + 3).trim()
    } else if (firstPart.includes('-')) {
      const idx = firstPart.indexOf('-')
      code = firstPart.substring(0, idx).trim().toUpperCase()
      name = firstPart.substring(idx + 1).trim()
    } else {
      code = firstPart.toUpperCase()
      name = code
        .split('_')
        .map((w) => w.charAt(0) + w.slice(1).toLowerCase())
        .join(' ')
    }

    // Validate code
    if (!code) {
      errors.push({
        line: lineNum,
        message: 'Feature code is required',
        content: line,
      })
      continue
    }

    if (!/^[A-Z][A-Z0-9_]*$/.test(code)) {
      errors.push({
        line: lineNum,
        message: `Invalid code "${code}": must be uppercase alphanumeric with underscores`,
        content: line,
      })
      continue
    }

    const description = parts[1] || name
    const criticalityStr = parts[2]?.toLowerCase() || 'medium'
    const criticality: FeatureCriticality =
      criticalityStr === 'critical'
        ? 'critical'
        : criticalityStr === 'high'
          ? 'high'
          : criticalityStr === 'low'
            ? 'low'
            : 'medium'

    // Update parent stack
    while (parentStack.length > 0 && parentStack[parentStack.length - 1].depth >= depth) {
      parentStack.pop()
    }

    const parentCode = parentStack.length > 0 ? parentStack[parentStack.length - 1].code : undefined

    features.push({
      code,
      name,
      description,
      criticality,
      depth,
      parentCode,
      lineNumber: lineNum,
    })

    parentStack.push({ code, depth })
  }

  return { features, errors }
}

// Feature tree preview item
function FeaturePreviewItem({
  feature,
  isExpanded,
  hasChildren,
  onToggle,
}: {
  feature: ParsedFeaturePreview
  isExpanded: boolean
  hasChildren: boolean
  onToggle: () => void
}) {
  return (
    <div
      className="flex items-center py-1 px-2 hover:bg-gray-50 rounded"
      style={{ paddingLeft: `${feature.depth * 16 + 8}px` }}
    >
      <div className="w-4 h-4 flex-shrink-0 mr-1">
        {hasChildren ? (
          <button onClick={onToggle} className="text-gray-400 hover:text-gray-600">
            {isExpanded ? <ChevronDown className="h-4 w-4" /> : <ChevronRight className="h-4 w-4" />}
          </button>
        ) : null}
      </div>
      <span className="font-mono text-sm text-blue-600 mr-2">{feature.code}</span>
      <span className="text-sm text-gray-900 mr-2">{feature.name}</span>
      <span className={`text-xs px-1.5 py-0.5 rounded ${getCriticalityColor(feature.criticality)}`}>
        {feature.criticality}
      </span>
      {feature.parentCode && (
        <span className="text-xs text-gray-400 ml-2">
          &larr; {feature.parentCode}
        </span>
      )}
    </div>
  )
}

export function FeatureListEditor({
  onImport,
  onImportComplete,
  existingFeaturesCount = 0,
}: FeatureListEditorProps) {
  const [text, setText] = useState('')
  const [clearExisting, setClearExisting] = useState(false)
  const [isImporting, setIsImporting] = useState(false)
  const [importResult, setImportResult] = useState<BulkImportFeaturesResponse | null>(null)
  const [expandedCodes, setExpandedCodes] = useState<Set<string>>(new Set())

  // Parse on every text change
  const parseResult = useMemo(() => parseFeatureText(text), [text])

  // Build tree structure for preview
  const featureTree = useMemo(() => {
    return parseResult.features.map((f) => ({
      ...f,
      hasChildren: parseResult.features.some((c) => c.parentCode === f.code),
    }))
  }, [parseResult.features])

  // Get visible features (respecting expand state)
  const visibleFeatures = useMemo(() => {
    const result: typeof featureTree = []
    const hiddenParents = new Set<string>()

    for (const feature of featureTree) {
      // Check if any ancestor is collapsed
      let ancestorHidden = false
      let currentParent = feature.parentCode
      while (currentParent) {
        if (hiddenParents.has(currentParent) || !expandedCodes.has(currentParent)) {
          ancestorHidden = true
          break
        }
        const parent = featureTree.find((f) => f.code === currentParent)
        currentParent = parent?.parentCode
      }

      if (ancestorHidden) {
        hiddenParents.add(feature.code)
        continue
      }

      result.push(feature)

      // If this feature is collapsed and has children, mark as hidden
      if (feature.hasChildren && !expandedCodes.has(feature.code)) {
        hiddenParents.add(feature.code)
      }
    }

    return result
  }, [featureTree, expandedCodes])

  const handleToggle = useCallback((code: string) => {
    setExpandedCodes((prev) => {
      const next = new Set(prev)
      if (next.has(code)) {
        next.delete(code)
      } else {
        next.add(code)
      }
      return next
    })
  }, [])

  const expandAll = useCallback(() => {
    setExpandedCodes(new Set(featureTree.filter((f) => f.hasChildren).map((f) => f.code)))
  }, [featureTree])

  const collapseAll = useCallback(() => {
    setExpandedCodes(new Set())
  }, [])

  const handleImport = async () => {
    if (!text.trim() || parseResult.features.length === 0) return

    setIsImporting(true)
    setImportResult(null)

    try {
      const result = await onImport({
        text,
        indent_size: INDENT_SIZE,
        clear_existing: clearExisting,
      })
      setImportResult(result)

      if (result.created_count > 0) {
        onImportComplete?.()
      }
    } catch (error: any) {
      setImportResult({
        created_count: 0,
        failed_count: parseResult.features.length,
        parse_errors: [],
        create_errors: [{ feature_code: '*', message: error.message || 'Import failed' }],
        created_features: [],
      })
    } finally {
      setIsImporting(false)
    }
  }

  const handleLoadExample = () => {
    setText(EXAMPLE_TEXT)
    setImportResult(null)
    expandAll()
  }

  const handleClear = () => {
    setText('')
    setImportResult(null)
  }

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h3 className="text-lg font-medium text-gray-900">Bulk Import Features</h3>
          <p className="text-sm text-gray-500">
            Paste features in indented text format. Use 2 spaces for hierarchy.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="outline" size="sm" onClick={handleLoadExample}>
            Load Example
          </Button>
          <Button variant="outline" size="sm" onClick={handleClear}>
            <Trash2 className="h-4 w-4 mr-1" />
            Clear
          </Button>
        </div>
      </div>

      {/* Format help */}
      <div className="bg-gray-50 border border-gray-200 rounded-lg p-3">
        <div className="text-xs text-gray-600 font-mono">
          <div className="font-semibold mb-1">Format:</div>
          <div>CODE - Name | Description (optional) | criticality (optional)</div>
          <div className="mt-1 text-gray-500">
            Indent with 2 spaces for children. Criticality: critical, high, medium, low
          </div>
        </div>
      </div>

      <div className="grid grid-cols-2 gap-4">
        {/* Text input */}
        <div className="space-y-2">
          <label className="text-sm font-medium text-gray-700">Feature List</label>
          <textarea
            value={text}
            onChange={(e) => {
              setText(e.target.value)
              setImportResult(null)
            }}
            placeholder={`AUTH - Authentication | All auth features | critical
  LOGIN - User Login
  REGISTER - Registration
PAYMENT - Payment Processing`}
            className="w-full h-80 font-mono text-sm border border-gray-300 rounded-lg p-3 focus:ring-2 focus:ring-blue-500 focus:border-blue-500"
          />
          <div className="flex items-center justify-between text-xs text-gray-500">
            <span>
              {parseResult.features.length} features, {parseResult.errors.length} errors
            </span>
            <span>Lines: {text.split('\n').length}</span>
          </div>
        </div>

        {/* Preview */}
        <div className="space-y-2">
          <div className="flex items-center justify-between">
            <label className="text-sm font-medium text-gray-700">Preview</label>
            <div className="flex items-center gap-2">
              <button
                onClick={expandAll}
                className="text-xs text-gray-500 hover:text-gray-700"
              >
                Expand all
              </button>
              <button
                onClick={collapseAll}
                className="text-xs text-gray-500 hover:text-gray-700"
              >
                Collapse all
              </button>
            </div>
          </div>
          <div className="h-80 border border-gray-300 rounded-lg overflow-y-auto bg-white">
            {visibleFeatures.length > 0 ? (
              <div className="p-2">
                {visibleFeatures.map((feature) => (
                  <FeaturePreviewItem
                    key={`${feature.code}-${feature.lineNumber}`}
                    feature={feature}
                    isExpanded={expandedCodes.has(feature.code)}
                    hasChildren={feature.hasChildren}
                    onToggle={() => handleToggle(feature.code)}
                  />
                ))}
              </div>
            ) : (
              <div className="h-full flex items-center justify-center text-gray-400">
                <div className="text-center">
                  <Eye className="h-8 w-8 mx-auto mb-2" />
                  <p className="text-sm">Enter features to see preview</p>
                </div>
              </div>
            )}
          </div>
        </div>
      </div>

      {/* Parse errors */}
      {parseResult.errors.length > 0 && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-4">
          <h4 className="text-sm font-medium text-red-800 flex items-center gap-2">
            <AlertCircle className="h-4 w-4" />
            Parse Errors ({parseResult.errors.length})
          </h4>
          <ul className="mt-2 space-y-1">
            {parseResult.errors.slice(0, 5).map((error, i) => (
              <li key={i} className="text-xs text-red-700">
                Line {error.line}: {error.message}
              </li>
            ))}
            {parseResult.errors.length > 5 && (
              <li className="text-xs text-red-600 italic">
                ...and {parseResult.errors.length - 5} more errors
              </li>
            )}
          </ul>
        </div>
      )}

      {/* Import result */}
      {importResult && (
        <div
          className={`border rounded-lg p-4 ${
            importResult.created_count > 0
              ? 'bg-green-50 border-green-200'
              : 'bg-red-50 border-red-200'
          }`}
        >
          <h4
            className={`text-sm font-medium flex items-center gap-2 ${
              importResult.created_count > 0 ? 'text-green-800' : 'text-red-800'
            }`}
          >
            {importResult.created_count > 0 ? (
              <CheckCircle2 className="h-4 w-4" />
            ) : (
              <AlertCircle className="h-4 w-4" />
            )}
            Import Result
          </h4>
          <div className="mt-2 text-sm">
            <p
              className={importResult.created_count > 0 ? 'text-green-700' : 'text-red-700'}
            >
              Created: {importResult.created_count} features
            </p>
            {importResult.failed_count > 0 && (
              <p className="text-red-700">Failed: {importResult.failed_count}</p>
            )}
          </div>
          {importResult.create_errors.length > 0 && (
            <ul className="mt-2 space-y-1">
              {importResult.create_errors.slice(0, 5).map((error, i) => (
                <li key={i} className="text-xs text-red-700">
                  {error.feature_code}: {error.message}
                </li>
              ))}
            </ul>
          )}
        </div>
      )}

      {/* Actions */}
      <div className="flex items-center justify-between pt-4 border-t border-gray-200">
        <div className="flex items-center gap-4">
          {existingFeaturesCount > 0 && (
            <label className="flex items-center gap-2 text-sm">
              <input
                type="checkbox"
                checked={clearExisting}
                onChange={(e) => setClearExisting(e.target.checked)}
                className="rounded border-gray-300 text-blue-600 focus:ring-blue-500"
              />
              <span className="text-gray-700">
                Clear existing features ({existingFeaturesCount})
              </span>
            </label>
          )}
        </div>
        <Button
          onClick={handleImport}
          disabled={
            isImporting || parseResult.features.length === 0 || parseResult.errors.length > 0
          }
          loading={isImporting}
        >
          <Upload className="h-4 w-4 mr-2" />
          Import {parseResult.features.length} Features
        </Button>
      </div>
    </div>
  )
}
