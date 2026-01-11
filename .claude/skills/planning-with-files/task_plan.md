# Task Plan: YAML Rules Management Feature

## Goal
Cho phép người dùng tạo, chỉnh sửa, và quản lý các YAML rules (ast-grep) cho từng project, với YAML Editor có preview real-time.

## User Requirements
- **Scope**: Per-Project rules (mỗi project có custom rules riêng)
- **UI**: YAML Editor với syntax highlighting, auto-complete, và match preview
- **Rule Types**: Hỗ trợ custom rule types ngoài definitions/calls/imports

## Phases
- [ ] Phase 1: Database Schema - Tạo migration cho bảng project_rules
- [ ] Phase 2: Backend Models - Tạo project_rule.rs với các structs
- [ ] Phase 3: Backend Service - Implement ProjectRuleService (CRUD + test_rule)
- [ ] Phase 4: Backend API - Tạo handlers và đăng ký routes
- [ ] Phase 5: RuleLoader Integration - Thêm hỗ trợ project rules
- [ ] Phase 6: Frontend Components - RulesPage, RuleEditor, RulePreview
- [ ] Phase 7: Testing - Unit tests và Integration tests

## Key Questions
1. ~~Scope: Per-project hay global?~~ → Per-project
2. ~~UI Type: Visual builder hay YAML editor?~~ → YAML Editor with Preview
3. ~~Rule types: Chỉ builtin hay custom?~~ → Hỗ trợ custom rule types

## Decisions Made
- **Storage**: YAML content lưu trong MySQL (TEXT field), không dùng filesystem
- **Priority**: Project rules > Builtin rules (override by rule_id)
- **RuleSource**: Sử dụng enum `RuleSource::Project(project_id)` đã có sẵn

## Files to Create
| File | Purpose |
|------|---------|
| `backend/migrations/xxx_create_project_rules_table.sql` | Database schema |
| `backend/src/models/project_rule.rs` | Data models |
| `backend/src/services/project_rule_service.rs` | Business logic |
| `backend/src/api/project_rules.rs` | HTTP handlers |
| `frontend/src/components/rules/*.tsx` | UI components |
| `frontend/src/hooks/useProjectRules.ts` | API hooks |

## Files to Modify
| File | Changes |
|------|---------|
| `backend/src/models/mod.rs` | Export project_rule module |
| `backend/src/services/mod.rs` | Export ProjectRuleService |
| `backend/src/api/mod.rs` | Export project_rules module |
| `backend/src/api/projects.rs` | Add routes to configure_projects() |
| `backend/src/main.rs` | Register ProjectRuleService |
| `backend/src/parsers/rules/loader.rs` | Add load_project_rules() |
| `backend/src/parsers/rules/extractor.rs` | Add with_project_rules() |

## Errors Encountered
- (none yet)

## Status
**Currently in Phase 0** - Planning complete, ready to start Phase 1
