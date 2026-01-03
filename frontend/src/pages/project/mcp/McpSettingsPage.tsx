// MCP Settings Page - Token management and configuration guides for AI tools
import { useState, useEffect, useCallback } from 'react'
import { useParams } from 'react-router-dom'
import { Button } from '@/components/ui/Button'
import { Input } from '@/components/ui/Input'
import { Skeleton } from '@/components/ui/Skeleton'
import { Modal } from '@/components/ui/Modal'
import { mcpTokensApi, ProjectToken } from '@/services/api/mcp-tokens'

// Tool configuration templates
const AI_TOOLS = [
  {
    id: 'claude-code',
    name: 'Claude Code',
    icon: '🤖',
    description: 'Anthropic\'s AI coding assistant in terminal',
    configType: 'mcp-config',
    docsUrl: 'https://docs.anthropic.com/claude-code',
  },
  {
    id: 'cursor',
    name: 'Cursor',
    icon: '⚡',
    description: 'AI-first code editor with MCP support',
    configType: 'mcp-config',
    docsUrl: 'https://cursor.sh/docs',
  },
  {
    id: 'continue',
    name: 'Continue',
    icon: '🔄',
    description: 'Open-source AI code assistant',
    configType: 'mcp-config',
    docsUrl: 'https://continue.dev/docs',
  },
  {
    id: 'cline',
    name: 'Cline',
    icon: '💻',
    description: 'VS Code extension with autonomous coding',
    configType: 'mcp-config',
    docsUrl: 'https://github.com/saoudrizwan/claude-dev',
  },
  {
    id: 'github-copilot',
    name: 'GitHub Copilot',
    icon: '🐙',
    description: 'GitHub\'s AI pair programmer (REST API)',
    configType: 'rest-api',
    docsUrl: 'https://docs.github.com/copilot',
  },
  {
    id: 'custom',
    name: 'Custom Integration',
    icon: '🔧',
    description: 'Direct REST API integration',
    configType: 'rest-api',
    docsUrl: null,
  },
]

export function McpSettingsPage() {
  const { id: projectId } = useParams<{ id: string }>()

  // Token management state
  const [tokens, setTokens] = useState<ProjectToken[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [showCreateModal, setShowCreateModal] = useState(false)
  const [showConfigModal, setShowConfigModal] = useState(false)
  const [selectedTool, setSelectedTool] = useState<typeof AI_TOOLS[0] | null>(null)
  const [selectedTokenId, setSelectedTokenId] = useState<string | null>(null)
  const [newTokenName, setNewTokenName] = useState('')
  const [newTokenDays, setNewTokenDays] = useState<number | undefined>(undefined)
  const [creating, setCreating] = useState(false)
  const [createdToken, setCreatedToken] = useState<string | null>(null)
  const [copiedToken, setCopiedToken] = useState(false)

  // Get active tokens for selection
  const activeTokens = tokens.filter(t => t.is_active && t.token_value)
  const selectedToken = activeTokens.find(t => t.id === selectedTokenId) || activeTokens[0]

  // Get API base URL from environment or window location
  const getApiBaseUrl = useCallback(() => {
    const apiUrl = import.meta.env.VITE_API_URL || ''
    if (apiUrl) return apiUrl
    // Fallback to current origin with /api
    return `${window.location.origin}/api`
  }, [])

  const loadTokens = useCallback(async () => {
    if (!projectId) return
    setLoading(true)
    setError(null)
    try {
      const data = await mcpTokensApi.list(projectId)
      setTokens(data)
    } catch (e) {
      setError('Failed to load tokens')
      console.error(e)
    } finally {
      setLoading(false)
    }
  }, [projectId])

  useEffect(() => {
    loadTokens()
  }, [loadTokens])

  const handleCreateToken = async () => {
    if (!projectId || !newTokenName.trim()) return
    setCreating(true)
    try {
      const result = await mcpTokensApi.create(projectId, {
        name: newTokenName.trim(),
        expires_in_days: newTokenDays,
      })
      setCreatedToken(result.token)
      setNewTokenName('')
      setNewTokenDays(undefined)
      await loadTokens()
    } catch (e) {
      console.error('Failed to create token:', e)
      setError('Failed to create token')
    } finally {
      setCreating(false)
    }
  }

  const handleRevokeToken = async (tokenId: string) => {
    if (!projectId) return
    if (!confirm('Are you sure you want to revoke this token? This action cannot be undone.')) return
    try {
      await mcpTokensApi.revoke(projectId, tokenId)
      await loadTokens()
    } catch (e) {
      console.error('Failed to revoke token:', e)
    }
  }

  const copyToClipboard = (text: string) => {
    navigator.clipboard.writeText(text)
    setCopiedToken(true)
    setTimeout(() => setCopiedToken(false), 2000)
  }

  const openConfigGuide = (tool: typeof AI_TOOLS[0]) => {
    setSelectedTool(tool)
    setShowConfigModal(true)
  }

  const closeCreateModal = () => {
    setShowCreateModal(false)
    setCreatedToken(null)
    setNewTokenName('')
    setNewTokenDays(undefined)
  }

  // Generate configuration for different tools
  const generateMcpConfig = (token: string) => {
    const apiUrl = getApiBaseUrl()
    return {
      mcpServers: {
        'code-kb': {
          url: `${apiUrl}/mcp`,
          headers: {
            Authorization: `Bearer ${token}`,
          },
        },
      },
    }
  }

  const generateRestApiExample = (token: string) => {
    const apiUrl = getApiBaseUrl()
    return `# Search for code
curl -X POST "${apiUrl}/mcp/search" \\
  -H "Authorization: Bearer ${token}" \\
  -H "Content-Type: application/json" \\
  -d '{
    "query": "payment processing function",
    "limit": 10,
    "include_code": true
  }'

# Get related nodes
curl -X POST "${apiUrl}/mcp/related" \\
  -H "Authorization: Bearer ${token}" \\
  -H "Content-Type: application/json" \\
  -d '{
    "qualified_name": "payment.StripeService.charge",
    "relationship_types": ["calls", "called_by"],
    "depth": 2
  }'`
  }

  if (loading) {
    return (
      <div className="p-6 max-w-5xl mx-auto space-y-6">
        <Skeleton className="h-10 w-64" />
        <Skeleton className="h-48" />
        <Skeleton className="h-64" />
      </div>
    )
  }

  return (
    <div className="p-6 max-w-5xl mx-auto">
      {/* Header */}
      <div className="mb-8">
        <h1 className="text-2xl font-bold text-gray-900 dark:text-gray-100">
          MCP Settings
        </h1>
        <p className="text-gray-600 dark:text-gray-400 mt-1">
          Connect AI coding assistants to your codebase knowledge graph
        </p>
      </div>

      {/* Error */}
      {error && (
        <div className="p-4 bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 rounded-md mb-6">
          <p className="text-red-700 dark:text-red-300">{error}</p>
          <Button variant="outline" className="mt-2" onClick={loadTokens}>
            Retry
          </Button>
        </div>
      )}

      {/* Section 1: API Tokens */}
      <section className="bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg p-6 mb-6">
        <div className="flex items-center justify-between mb-4">
          <div>
            <h2 className="text-lg font-semibold text-gray-900 dark:text-gray-100">
              API Tokens
            </h2>
            <p className="text-sm text-gray-500 dark:text-gray-400">
              Create tokens to authenticate AI tools with your project
            </p>
          </div>
          <Button onClick={() => setShowCreateModal(true)}>
            <svg className="w-4 h-4 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
            </svg>
            Create Token
          </Button>
        </div>

        {tokens.length === 0 ? (
          <div className="text-center py-8 text-gray-500 dark:text-gray-400">
            <svg className="w-12 h-12 mx-auto mb-4 text-gray-300 dark:text-gray-600" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z" />
            </svg>
            <p>No tokens yet. Create one to get started.</p>
          </div>
        ) : (
          <div className="space-y-3">
            {tokens.map((token) => (
              <div
                key={token.id}
                className={`p-4 border rounded-lg ${
                  token.is_active
                    ? 'border-gray-200 dark:border-gray-700'
                    : 'border-red-200 dark:border-red-800 bg-red-50 dark:bg-red-900/10'
                }`}
              >
                <div className="flex items-center justify-between mb-2">
                  <div className="flex items-center gap-3">
                    <span className="font-medium text-gray-900 dark:text-gray-100">
                      {token.name}
                    </span>
                    {!token.is_active && (
                      <span className="px-2 py-0.5 text-xs bg-red-100 text-red-700 dark:bg-red-900/30 dark:text-red-400 rounded">
                        Revoked
                      </span>
                    )}
                    {token.is_active && (
                      <span className="px-2 py-0.5 text-xs bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400 rounded">
                        Active
                      </span>
                    )}
                  </div>
                  {token.is_active && (
                    <Button
                      variant="ghost"
                      size="sm"
                      onClick={() => handleRevokeToken(token.id)}
                      className="text-red-500 hover:text-red-700"
                    >
                      Revoke
                    </Button>
                  )}
                </div>

                {/* Token Value Display */}
                {token.token_value && (
                  <div className="relative mb-2">
                    <code className="block p-3 bg-gray-100 dark:bg-gray-900 rounded-lg text-sm font-mono break-all pr-20">
                      {token.token_value}
                    </code>
                    <Button
                      variant="outline"
                      size="sm"
                      className="absolute top-1.5 right-1.5"
                      onClick={() => copyToClipboard(token.token_value!)}
                    >
                      {copiedToken ? 'Copied!' : 'Copy'}
                    </Button>
                  </div>
                )}

                <div className="text-sm text-gray-500 dark:text-gray-400">
                  Created {new Date(token.created_at).toLocaleDateString()}
                  {token.expires_at && (
                    <> • Expires {new Date(token.expires_at).toLocaleDateString()}</>
                  )}
                  {token.last_used_at && (
                    <> • Last used {new Date(token.last_used_at).toLocaleString()}</>
                  )}
                </div>
              </div>
            ))}
          </div>
        )}
      </section>

      {/* Section 2: AI Tool Configuration */}
      <section className="bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg p-6">
        <div className="mb-4">
          <h2 className="text-lg font-semibold text-gray-900 dark:text-gray-100">
            Configure AI Tools
          </h2>
          <p className="text-sm text-gray-500 dark:text-gray-400">
            Select an AI tool to see configuration instructions
          </p>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {AI_TOOLS.map((tool) => (
            <button
              key={tool.id}
              onClick={() => openConfigGuide(tool)}
              className="p-4 border border-gray-200 dark:border-gray-700 rounded-lg hover:border-blue-500 dark:hover:border-blue-400 hover:bg-blue-50 dark:hover:bg-blue-900/20 transition-colors text-left"
            >
              <div className="flex items-center gap-3 mb-2">
                <span className="text-2xl">{tool.icon}</span>
                <span className="font-medium text-gray-900 dark:text-gray-100">
                  {tool.name}
                </span>
              </div>
              <p className="text-sm text-gray-500 dark:text-gray-400">
                {tool.description}
              </p>
              <div className="mt-2">
                <span className={`inline-block px-2 py-0.5 text-xs rounded ${
                  tool.configType === 'mcp-config'
                    ? 'bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400'
                    : 'bg-blue-100 text-blue-700 dark:bg-blue-900/30 dark:text-blue-400'
                }`}>
                  {tool.configType === 'mcp-config' ? 'MCP Protocol' : 'REST API'}
                </span>
              </div>
            </button>
          ))}
        </div>
      </section>

      {/* Create Token Modal */}
      <Modal
        open={showCreateModal}
        onOpenChange={closeCreateModal}
        title={createdToken ? 'Token Created!' : 'Create API Token'}
      >
        {createdToken ? (
          <div className="space-y-4">
            <div className="p-4 bg-yellow-50 dark:bg-yellow-900/20 border border-yellow-200 dark:border-yellow-700 rounded-lg">
              <div className="flex items-start gap-2">
                <svg className="w-5 h-5 text-yellow-600 dark:text-yellow-400 mt-0.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
                </svg>
                <div>
                  <p className="font-medium text-yellow-800 dark:text-yellow-200">
                    Save this token now!
                  </p>
                  <p className="text-sm text-yellow-700 dark:text-yellow-300">
                    You won't be able to see it again after closing this dialog.
                  </p>
                </div>
              </div>
            </div>

            <div className="relative">
              <code className="block p-4 bg-gray-100 dark:bg-gray-900 rounded-lg text-sm font-mono break-all">
                {createdToken}
              </code>
              <Button
                variant="outline"
                size="sm"
                className="absolute top-2 right-2"
                onClick={() => copyToClipboard(createdToken)}
              >
                {copiedToken ? (
                  <>
                    <svg className="w-4 h-4 mr-1 text-green-500" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
                    </svg>
                    Copied!
                  </>
                ) : (
                  <>
                    <svg className="w-4 h-4 mr-1" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
                    </svg>
                    Copy
                  </>
                )}
              </Button>
            </div>

            <div className="flex justify-end">
              <Button onClick={closeCreateModal}>Done</Button>
            </div>
          </div>
        ) : (
          <div className="space-y-4">
            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Token Name
              </label>
              <Input
                value={newTokenName}
                onChange={(e) => setNewTokenName(e.target.value)}
                placeholder="e.g., Claude Code, Cursor, CI/CD"
              />
              <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">
                A descriptive name to identify this token
              </p>
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 dark:text-gray-300 mb-1">
                Expires In (days)
              </label>
              <Input
                type="number"
                value={newTokenDays ?? ''}
                onChange={(e) => setNewTokenDays(e.target.value ? parseInt(e.target.value) : undefined)}
                placeholder="Never expires"
                min={1}
              />
              <p className="text-xs text-gray-500 dark:text-gray-400 mt-1">
                Leave empty for no expiration
              </p>
            </div>

            <div className="flex justify-end gap-2 pt-4">
              <Button variant="outline" onClick={closeCreateModal}>
                Cancel
              </Button>
              <Button onClick={handleCreateToken} disabled={creating || !newTokenName.trim()}>
                {creating ? 'Creating...' : 'Create Token'}
              </Button>
            </div>
          </div>
        )}
      </Modal>

      {/* Configuration Guide Modal */}
      <Modal
        open={showConfigModal}
        onOpenChange={setShowConfigModal}
        title={selectedTool ? `Configure ${selectedTool.name}` : 'Configuration Guide'}
      >
        {selectedTool && (
          <div className="space-y-4">
            {activeTokens.length === 0 ? (
              <div className="p-4 bg-yellow-50 dark:bg-yellow-900/20 border border-yellow-200 dark:border-yellow-700 rounded-lg">
                <p className="text-yellow-800 dark:text-yellow-200">
                  You need to create an API token first before configuring {selectedTool.name}.
                </p>
                <Button
                  variant="outline"
                  size="sm"
                  className="mt-2"
                  onClick={() => {
                    setShowConfigModal(false)
                    setShowCreateModal(true)
                  }}
                >
                  Create Token
                </Button>
              </div>
            ) : (
              <>
                {/* Token Selector */}
                <div className="p-3 bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-700 rounded-lg">
                  <label className="block text-sm font-medium text-blue-800 dark:text-blue-200 mb-2">
                    Select Token to Use
                  </label>
                  <select
                    value={selectedToken?.id || ''}
                    onChange={(e) => setSelectedTokenId(e.target.value)}
                    className="w-full px-3 py-2 border border-blue-300 dark:border-blue-600 rounded-lg bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 text-sm"
                  >
                    {activeTokens.map((token) => (
                      <option key={token.id} value={token.id}>
                        {token.name}
                      </option>
                    ))}
                  </select>
                </div>

                {selectedTool.configType === 'mcp-config' ? (
                  <McpConfigGuide
                    tool={selectedTool}
                    config={generateMcpConfig(selectedToken?.token_value || 'YOUR_TOKEN')}
                    onCopy={copyToClipboard}
                    copied={copiedToken}
                  />
                ) : (
                  <RestApiGuide
                    tool={selectedTool}
                    example={generateRestApiExample(selectedToken?.token_value || 'YOUR_TOKEN')}
                    onCopy={copyToClipboard}
                    copied={copiedToken}
                  />
                )}

                {selectedTool.docsUrl && (
                  <div className="pt-4 border-t border-gray-200 dark:border-gray-700">
                    <a
                      href={selectedTool.docsUrl}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="text-blue-600 dark:text-blue-400 hover:underline text-sm flex items-center gap-1"
                    >
                      <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14" />
                      </svg>
                      {selectedTool.name} Documentation
                    </a>
                  </div>
                )}
              </>
            )}
          </div>
        )}
      </Modal>
    </div>
  )
}

// MCP Configuration Guide Component
function McpConfigGuide({
  tool,
  config,
  onCopy,
  copied,
}: {
  tool: typeof AI_TOOLS[0]
  config: object
  onCopy: (text: string) => void
  copied: boolean
}) {
  const configJson = JSON.stringify(config, null, 2)

  // Get tool-specific instructions
  const getToolInstructions = () => {
    switch (tool.id) {
      case 'claude-code':
        return {
          configPath: '.mcp.json (in project root) or ~/.claude.json',
          steps: [
            {
              title: 'Step 1: Create configuration file',
              content: (
                <>
                  <p className="text-sm text-gray-600 dark:text-gray-400 mb-2">
                    Create a <code className="px-1 py-0.5 bg-gray-100 dark:bg-gray-900 rounded">.mcp.json</code> file in your project root, or add to your global <code className="px-1 py-0.5 bg-gray-100 dark:bg-gray-900 rounded">~/.claude.json</code>
                  </p>
                </>
              )
            },
            {
              title: 'Step 2: Add this MCP server configuration',
              content: (
                <div className="relative">
                  <pre className="p-4 bg-gray-100 dark:bg-gray-900 rounded-lg text-sm font-mono overflow-x-auto">
                    {configJson}
                  </pre>
                  <Button
                    variant="outline"
                    size="sm"
                    className="absolute top-2 right-2"
                    onClick={() => onCopy(configJson)}
                  >
                    {copied ? 'Copied!' : 'Copy'}
                  </Button>
                </div>
              )
            },
            {
              title: 'Step 3: Restart Claude Code',
              content: (
                <p className="text-sm text-gray-600 dark:text-gray-400">
                  Restart Claude Code or run <code className="px-1 py-0.5 bg-gray-100 dark:bg-gray-900 rounded">/mcp</code> to reload MCP servers.
                </p>
              )
            }
          ]
        }
      case 'cursor':
        return {
          configPath: '.cursor/mcp.json (in project root)',
          steps: [
            {
              title: 'Step 1: Create configuration file',
              content: (
                <code className="block p-3 bg-gray-100 dark:bg-gray-900 rounded-lg text-sm font-mono">
                  .cursor/mcp.json
                </code>
              )
            },
            {
              title: 'Step 2: Add this MCP server configuration',
              content: (
                <div className="relative">
                  <pre className="p-4 bg-gray-100 dark:bg-gray-900 rounded-lg text-sm font-mono overflow-x-auto">
                    {configJson}
                  </pre>
                  <Button
                    variant="outline"
                    size="sm"
                    className="absolute top-2 right-2"
                    onClick={() => onCopy(configJson)}
                  >
                    {copied ? 'Copied!' : 'Copy'}
                  </Button>
                </div>
              )
            },
            {
              title: 'Step 3: Restart Cursor',
              content: (
                <p className="text-sm text-gray-600 dark:text-gray-400">
                  Restart Cursor to load the new configuration.
                </p>
              )
            }
          ]
        }
      default:
        return {
          configPath: '~/.config/mcp/config.json',
          steps: [
            {
              title: 'Step 1: Open your configuration file',
              content: (
                <code className="block p-3 bg-gray-100 dark:bg-gray-900 rounded-lg text-sm font-mono">
                  ~/.config/mcp/config.json
                </code>
              )
            },
            {
              title: 'Step 2: Add this MCP server configuration',
              content: (
                <div className="relative">
                  <pre className="p-4 bg-gray-100 dark:bg-gray-900 rounded-lg text-sm font-mono overflow-x-auto">
                    {configJson}
                  </pre>
                  <Button
                    variant="outline"
                    size="sm"
                    className="absolute top-2 right-2"
                    onClick={() => onCopy(configJson)}
                  >
                    {copied ? 'Copied!' : 'Copy'}
                  </Button>
                </div>
              )
            },
            {
              title: 'Step 3: Restart the application',
              content: (
                <p className="text-sm text-gray-600 dark:text-gray-400">
                  Restart the application to load the new configuration.
                </p>
              )
            }
          ]
        }
    }
  }

  const instructions = getToolInstructions()

  return (
    <div className="space-y-4">
      {instructions.steps.map((step, index) => (
        <div key={index}>
          <h3 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
            {step.title}
          </h3>
          {step.content}
        </div>
      ))}

      <div className="p-4 bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-700 rounded-lg">
        <h4 className="font-medium text-blue-800 dark:text-blue-200 mb-1">Available Tools</h4>
        <ul className="text-sm text-blue-700 dark:text-blue-300 space-y-1">
          <li>• <code>search</code> - Hybrid search for code definitions</li>
          <li>• <code>get_related_nodes</code> - Find related code (calls, dependencies)</li>
        </ul>
      </div>
    </div>
  )
}

// REST API Guide Component
function RestApiGuide({
  tool: _tool,
  example,
  onCopy,
  copied,
}: {
  tool: typeof AI_TOOLS[0]
  example: string
  onCopy: (text: string) => void
  copied: boolean
}) {
  return (
    <div className="space-y-4">
      <div>
        <h3 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
          API Endpoints
        </h3>
        <div className="space-y-2">
          <div className="p-3 bg-gray-100 dark:bg-gray-900 rounded-lg">
            <code className="text-sm font-mono">
              <span className="text-green-600">POST</span> /api/mcp/search
            </code>
            <p className="text-xs text-gray-500 mt-1">
              Search for code definitions using natural language
            </p>
          </div>
          <div className="p-3 bg-gray-100 dark:bg-gray-900 rounded-lg">
            <code className="text-sm font-mono">
              <span className="text-green-600">POST</span> /api/mcp/related
            </code>
            <p className="text-xs text-gray-500 mt-1">
              Get related nodes (calls, dependencies, usages)
            </p>
          </div>
          <div className="p-3 bg-gray-100 dark:bg-gray-900 rounded-lg">
            <code className="text-sm font-mono">
              <span className="text-blue-600">GET</span> /api/mcp/tools
            </code>
            <p className="text-xs text-gray-500 mt-1">
              List available MCP tools
            </p>
          </div>
        </div>
      </div>

      <div>
        <h3 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
          Example Usage
        </h3>
        <div className="relative">
          <pre className="p-4 bg-gray-100 dark:bg-gray-900 rounded-lg text-sm font-mono overflow-x-auto whitespace-pre-wrap">
            {example}
          </pre>
          <Button
            variant="outline"
            size="sm"
            className="absolute top-2 right-2"
            onClick={() => onCopy(example)}
          >
            {copied ? 'Copied!' : 'Copy'}
          </Button>
        </div>
      </div>

      <div>
        <h3 className="text-sm font-medium text-gray-700 dark:text-gray-300 mb-2">
          Authentication
        </h3>
        <p className="text-sm text-gray-600 dark:text-gray-400">
          Include your API token in the <code className="px-1 py-0.5 bg-gray-100 dark:bg-gray-900 rounded">Authorization</code> header:
        </p>
        <code className="block mt-2 p-3 bg-gray-100 dark:bg-gray-900 rounded-lg text-sm font-mono">
          Authorization: Bearer pkt_your_token_here
        </code>
      </div>
    </div>
  )
}

export default McpSettingsPage
