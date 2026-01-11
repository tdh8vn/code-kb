// ParsingRulesPage - Configure YAML ast-grep rules before indexing
// This page allows users to customize parsing rules for their project

import { useParams, Link } from 'react-router-dom'
import { Layout } from '@/components/layout'
import { useProject } from '@/hooks/useProjects'
import { ProjectRulesEditor } from '@/components/rules'
import { Skeleton } from '@/components/ui'
import { ArrowLeft, AlertCircle, FileCode2, Info } from 'lucide-react'

export function ParsingRulesPage() {
  const { id } = useParams<{ id: string }>()
  const { data: projectData, isLoading: projectLoading } = useProject(id!)

  if (projectLoading) {
    return (
      <Layout>
        <div className="max-w-6xl mx-auto space-y-6">
          <Skeleton className="h-8 w-48" />
          <Skeleton className="h-32 w-full" />
          <Skeleton className="h-96 w-full" />
        </div>
      </Layout>
    )
  }

  if (!projectData?.project) {
    return (
      <Layout>
        <div className="max-w-6xl mx-auto">
          <div className="bg-red-50 border border-red-200 rounded-lg p-6 text-center">
            <AlertCircle className="h-10 w-10 text-red-500 mx-auto mb-3" />
            <h3 className="text-lg font-medium text-red-800">Project not found</h3>
          </div>
        </div>
      </Layout>
    )
  }

  const { project } = projectData

  return (
    <Layout>
      <div className="max-w-6xl mx-auto space-y-6">
        {/* Header */}
        <div className="flex items-center justify-between">
          <div>
            <Link
              to={`/projects/${id}`}
              className="inline-flex items-center text-sm text-gray-500 hover:text-gray-700 mb-2"
            >
              <ArrowLeft className="h-4 w-4 mr-1" />
              Back to Project
            </Link>
            <h1 className="text-2xl font-bold text-gray-900 flex items-center gap-2">
              <FileCode2 className="h-6 w-6" />
              Parsing Rules
            </h1>
            <p className="text-gray-500 mt-1">
              Configure YAML ast-grep rules for code parsing in <strong>{project.name}</strong>
            </p>
          </div>

          <div className="flex gap-2">
            <Link
              to={`/projects/${id}/index-plan`}
              className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 text-sm font-medium"
            >
              View Index Plan →
            </Link>
          </div>
        </div>

        {/* Info Banner */}
        <div className="bg-blue-50 border border-blue-200 rounded-lg p-4 flex items-start gap-3">
          <Info className="h-5 w-5 text-blue-500 mt-0.5 flex-shrink-0" />
          <div className="text-sm text-blue-800">
            <p className="font-medium mb-1">About Parsing Rules</p>
            <ul className="list-disc list-inside space-y-1 text-blue-700">
              <li>
                <strong>Definitions</strong>: Extract functions, classes, methods from source code
              </li>
              <li>
                <strong>Calls</strong>: Detect function/method calls and their relationships
              </li>
              <li>
                <strong>Imports</strong>: Parse import statements and module dependencies
              </li>
              <li>
                Custom rules can <strong>override</strong> builtin rules or add new extraction patterns
              </li>
              <li>
                Rules use <strong>ast-grep YAML syntax</strong> with metavariables like <code className="bg-blue-100 px-1 rounded">$VAR</code>
              </li>
            </ul>
          </div>
        </div>

        {/* Workflow Steps */}
        <div className="bg-gray-50 border rounded-lg p-4">
          <h3 className="text-sm font-medium text-gray-700 mb-3">Indexing Workflow</h3>
          <div className="flex items-center gap-2 text-sm">
            <Link
              to={`/projects/${id}/upload`}
              className="px-3 py-1.5 bg-green-100 text-green-700 rounded-full"
            >
              1. Upload Source
            </Link>
            <span className="text-gray-400">→</span>
            <span className="px-3 py-1.5 bg-blue-600 text-white rounded-full font-medium">
              2. Configure Rules ★
            </span>
            <span className="text-gray-400">→</span>
            <Link
              to={`/projects/${id}/index-plan`}
              className="px-3 py-1.5 bg-gray-200 text-gray-700 rounded-full hover:bg-gray-300"
            >
              3. Review Plan
            </Link>
            <span className="text-gray-400">→</span>
            <Link
              to={`/projects/${id}/indexing`}
              className="px-3 py-1.5 bg-gray-200 text-gray-700 rounded-full hover:bg-gray-300"
            >
              4. Run Indexing
            </Link>
          </div>
        </div>

        {/* Main Editor */}
        <div className="bg-white border rounded-lg p-6">
          <ProjectRulesEditor
            projectId={id!}
            onRulesChange={() => {
              // Could trigger a refresh of index plan if needed
              console.log('Rules changed, may need to regenerate index plan')
            }}
          />
        </div>

        {/* Help Section */}
        <div className="bg-gray-50 border rounded-lg p-4">
          <h3 className="text-sm font-medium text-gray-700 mb-2">Quick Reference: YAML Rule Structure</h3>
          <pre className="bg-gray-800 text-gray-100 p-4 rounded-md text-xs overflow-x-auto">
{`id: my-custom-rule        # Unique rule identifier
language: python          # Target language

rule:
  kind: function_definition    # AST node type to match
  has:
    field: name               # Field within the node
    pattern: $FUNC_NAME       # Metavariable capture

  # Optional: nested conditions
  all:
    - kind: parameters
      pattern: $PARAMS
    - kind: block
      has:
        kind: return_statement

# Metavariables:
#   $VAR   - Single node capture
#   $$VAR  - Optional capture
#   $$$VAR - Multiple nodes (rest pattern)`}
          </pre>
        </div>
      </div>
    </Layout>
  )
}
