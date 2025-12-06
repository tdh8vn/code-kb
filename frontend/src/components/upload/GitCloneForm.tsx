import { useForm } from 'react-hook-form'
import { zodResolver } from '@hookform/resolvers/zod'
import { z } from 'zod'
import { Button, Input } from '@/components/ui'
import { useGitClone } from '@/hooks/useProjects'
import { GitBranch, Lock, CheckCircle, AlertCircle } from 'lucide-react'

const gitCloneSchema = z.object({
  git_url: z
    .string()
    .min(1, 'Git URL is required')
    .url('Please enter a valid URL')
    .refine(
      (url) => url.includes('github.com') || url.includes('gitlab.com') || url.includes('bitbucket.org') || url.endsWith('.git'),
      'Please enter a valid Git repository URL'
    ),
  branch: z.string().optional(),
  auth_token: z.string().optional(),
})

type GitCloneFormData = z.infer<typeof gitCloneSchema>

interface GitCloneFormProps {
  projectId: string
  onSuccess?: () => void
}

export function GitCloneForm({ projectId, onSuccess }: GitCloneFormProps) {
  const cloneMutation = useGitClone()

  const {
    register,
    handleSubmit,
    formState: { errors },
  } = useForm<GitCloneFormData>({
    resolver: zodResolver(gitCloneSchema),
    defaultValues: {
      git_url: '',
      branch: '',
      auth_token: '',
    },
  })

  const onSubmit = async (data: GitCloneFormData) => {
    try {
      await cloneMutation.mutateAsync({
        id: projectId,
        data: {
          git_url: data.git_url,
          branch: data.branch || undefined,
          auth_token: data.auth_token || undefined,
        },
      })
      onSuccess?.()
    } catch (error) {
      console.error('Git clone failed:', error)
    }
  }

  return (
    <form onSubmit={handleSubmit(onSubmit)} className="space-y-4">
      <Input
        {...register('git_url')}
        label="Repository URL"
        placeholder="https://github.com/username/repo.git"
        error={errors.git_url?.message}
        helperText="Supports GitHub, GitLab, Bitbucket, and other Git providers"
      />

      <Input
        {...register('branch')}
        label="Branch (optional)"
        placeholder="main"
        error={errors.branch?.message}
        helperText="Leave empty to use the default branch"
      />

      <div>
        <label className="block text-sm font-medium text-gray-700 mb-1">
          <Lock className="h-4 w-4 inline mr-1" />
          Access Token (optional)
        </label>
        <input
          {...register('auth_token')}
          type="password"
          placeholder="ghp_xxxxxxxxxxxx"
          className={`w-full px-3 py-2 border rounded-md shadow-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-blue-500 ${
            errors.auth_token ? 'border-red-500' : 'border-gray-300'
          }`}
        />
        <p className="mt-1 text-sm text-gray-500">
          Required for private repositories
        </p>
        {errors.auth_token && (
          <p className="mt-1 text-sm text-red-600">{errors.auth_token.message}</p>
        )}
      </div>

      {/* Success State */}
      {cloneMutation.isSuccess && (
        <div className="flex items-center gap-2 p-3 bg-green-50 border border-green-200 rounded-md text-green-700">
          <CheckCircle className="h-5 w-5" />
          <span className="text-sm font-medium">Repository cloned successfully!</span>
        </div>
      )}

      {/* Error State */}
      {cloneMutation.isError && (
        <div className="flex items-center gap-2 p-3 bg-red-50 border border-red-200 rounded-md text-red-700">
          <AlertCircle className="h-5 w-5" />
          <span className="text-sm font-medium">
            Clone failed: {cloneMutation.error instanceof Error ? cloneMutation.error.message : 'Unknown error'}
          </span>
        </div>
      )}

      <Button
        type="submit"
        loading={cloneMutation.isPending}
        disabled={cloneMutation.isPending || cloneMutation.isSuccess}
        className="w-full"
      >
        <GitBranch className="h-4 w-4 mr-2" />
        Clone Repository
      </Button>
    </form>
  )
}
