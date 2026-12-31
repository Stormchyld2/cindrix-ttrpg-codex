# Catalyst reconciliation matrix

Where every capability of Catalyst went. Donor: `Stormchyld2/catalyst`, branch `test/combined-build-v3`, commit `ff7dbac6`, read only. The list is every command the donor registers (`src-tauri/src/lib.rs`, `generate_handler!`) and every screen (`src/lib/components`).

| Mark | Meaning |
|---|---|
| Kept | The same capability, on the shared project folders |
| Joined | One Codex feature does the work of several Catalyst ones |
| Changed | Kept with a difference that is named |
| Owner | Not in the Codex. Listed under "For the owner to decide" |
| Not needed | Served Catalyst's old database or its developers only |

"Kept" says it is implemented and tested. What was also tried in the built program is in `scripts/e2e.mjs`; what was tried on Windows is in `docs/DEVELOPMENT-LOG.md`. No row is owner accepted yet.

Catalyst keeps books in an SQLite cache and campaigns in files. The Codex may not use SQL, so everything here works on files: Markdown, YAML and JSON in the project's own folder.

## Projects and campaigns

| Catalyst | Mark | In the Codex |
|---|---|---|
| `create_new_campaign`; CampaignWizardDialog, QuickStartDialog | Kept | Campaigns, New campaign: guided, quick start and blank |
| `get_campaign_dashboard_summary`; ProjectDashboard, `get_project_dashboard_metrics` | Joined | The open campaign's card on Campaigns, and the Dashboard |
| `get_campaign_settings`, `update_campaign_settings` | Kept | Campaign settings |
| `create_blank_project`, `create_file_project`, `create_screenplay_project`, `create_new_book_foundation`; NewProjectDialog, NewBookFoundationDialog, StructureCreateDialog | Joined | New manuscript: prose or screenplay, one folder format. The book foundation's questionnaire is carried in code (`create_book`) and has no screen yet |
| `open_project_folder`, `initialize_project_root`, `get_project_root`, `get_project_paths`, `get_project` | Kept | Open folder. The project's identity is checked against `project.yaml` on every call |
| `get_recent_projects`, `get_all_projects`; StartScreen | Joined | The list on Campaigns |
| `delete_project` | Changed | Remove takes a project off the list. The Codex never deletes its folder |
| `update_project_settings`; ProjectSettings | Kept | About this manuscript: title, pen name, genre, subject, words and pages to reach |
| `get_app_settings`, `update_app_settings`, `reset_app_settings`; AuthorSettings | Kept | The same window: your name and address, kept on the computer and not in the project |
| `create_sample_project` | Kept | Example campaign: The Hollow Crown. Written for the fifth edition of another game, and marked so |
| `get_session_state`, `save_session_state` | Kept | The writing place of each project, the open campaign and the layout come back after a restart |

## World, wiki and adventures

| Catalyst | Mark | In the Codex |
|---|---|---|
| `get_story_development_index`, `get_story_development_document`, `get_story_development_folders`, `create_story_development_folder`; StoryDevelopmentWorkspace | Kept | World Builder. Adventures and Campaign Notes show their own folders of the same files |
| `get_story_development_asset` | Kept | Pictures in pages |
| `update_story_development_metadata`, `update_story_development_body`, `update_story_development_source` | Kept | Overview, text and source of a page |
| `move_story_development_document`, `delete_story_development_document`, `list_story_development_trash`, `restore_story_development_trash` | Kept | Rename and move, delete to the trash, restore |
| `resolve_project_link`, `get_project_backlinks` | Joined | The shared index: links, links back, search |
| `get_entity_template_registry`, `create_story_document_from_template`, `preview_story_document_template`, `apply_story_document_template`, `save_user_entity_template`, `delete_user_entity_template`; EntityTemplateManager | Kept | New page from a template, templates of your own |
| `get_references`, `get_characters`, `get_locations`, `create_reference`, `update_reference`, `delete_reference`; ReferencesPanel, ReferenceEditDialog | Joined | People, places and things are world pages. There is one record of each |
| `reclassify_references`; ReferenceClassificationDialog | Joined | Apply another template to the page |
| `get_scene_reference_items`, `get_scene_reference_state`, `save_scene_reference_state` | Changed | World, beside the text. Pages are kept for a chapter, not for a single scene |
| `detect_scene_references`, `detect_all_references`, `dismiss_suggestion`; SuggestionCard | Changed | Pages the text names are listed by themselves, so there is nothing to accept or dismiss |
| `preview_reference_copy`, `copy_references_between_projects`; CopyReferencesDialog | Changed | Import, Markdown: choose the other project's folder or page. It does not match pages with the same name |
| `get_field_definitions`, `get_all_field_definitions`, `create_field_definition`, `update_field_definition`, `delete_field_definition`, `reorder_field_definitions`; FieldDefinitionManager | Joined | The fields of a template of your own |
| `get_field_values`, `get_field_values_bulk`, `set_field_value`, `clear_field_value`; FieldRenderer | Joined | The page's own fields |
| `get_tags`, `get_entity_tags`, `get_all_entity_tags`, `tag_entity`, `untag_entity`, `create_tag`, `filter_entities`; TagSelector | Kept | Tags of a page, in its file, and the list by tag |
| `update_tag`, `delete_tag`, `reorder_tags`, `bulk_tag`, `bulk_untag`, `save_filter`, `get_saved_filters`, `delete_saved_filter`; TagManager | Owner | Colours, renaming a tag everywhere, tagging many pages at once and saved filters |
| Facts, relationships, events and continuity (`canon_*.rs`; the donor has no screen for them) | Kept | Facts and continuity, with a screen |

## Writing

| Catalyst | Mark | In the Codex |
|---|---|---|
| `get_write_projection`, `get_chapters`, `get_scenes`, `create_file_chapter`, `create_file_scene`, `create_chapter`, `create_scene`; ChapterWritingView, NovelEditor, ScenePanel, Sidebar | Kept | Writing |
| `save_file_chapter_prose`, `save_file_scene_prose`, `save_scene_prose`, `save_scene_page_prose`, `switch_scene_editor_mode`; PageView, ProseToolbar | Joined | One editor for chapters and scenes |
| `rename_chapter`, `rename_scene`; RenameDialog | Kept | Beside the text, under Plan |
| `reorder_file_chapters`, `reorder_chapters`, `reorder_scenes`, `move_scene_to_chapter` | Kept | Arrows, and the chapter list of a scene |
| `duplicate_chapter`, `duplicate_scene` | Changed | A chapter can be copied, with its scenes. One scene alone cannot |
| `archive_chapter`, `archive_scene`, `restore_chapter`, `restore_scene`, `get_archived_items`; ArchivePanel | Kept | Archive and snapshots |
| `delete_chapter`, `delete_scene`, `delete_part_and_chapters`, `get_chapter_content_counts`, `get_scene_beat_count`; PartDeleteDialog, ConfirmDialog | Changed | Archiving takes the place of deleting. Deleting for good is done with the file itself, in the project's Archive folder |
| `lock_chapter`, `unlock_chapter`, `lock_scene`, `unlock_scene` | Changed | A chapter is locked with its scenes. One scene alone cannot be |
| `set_chapter_is_part` | Kept | Opens a part |
| `save_scene_synopsis`, `update_chapter_synopsis`, `update_scene_metadata`, `update_file_scene_metadata`, `update_scene_planning_status`, `update_chapter_planning_status` | Kept | What happens, state and kind. The planning status follows from whether there is text |
| Previously | Kept | Before this, under Plan |
| `get_beats`, `create_beat`, `rename_beat`, `delete_beat`, `reorder_beats`, `get_file_outline`, `initialize_file_outline`, `save_file_outline`; OutlineWorkspace, BeatView | Joined | Outline: plotlines, scenes and beats |
| `save_beat_prose`, `split_beat`, `merge_beats` | Changed | Text belongs to the scene, not to a beat. The importers join the text of beats into their scene |
| `get_discovery_notes`, `create_discovery_note`, `update_discovery_note`, `delete_discovery_note`, `promote_discovery_note_to_beat` | Joined | Comments beside the text, and scenes marked Notes or To do |
| `get_search_documents`, `replace_prose_batch`; FindReplaceDialog | Kept | Find in the whole manuscript, replace in every chapter after a snapshot |
| `get_file_writing_stats`, `get_writing_stats`, `get_project_word_count`, `set_daily_writing_goal`, `reset_file_writing_session`, `reset_writing_session`; WritingProgress, WritingStatusBar | Kept | Words, goal, days in a row, this session |
| `get_page_count_estimate` | Kept | Pages of a screenplay, 250 words to a page as in Catalyst |
| SluglineInput | Changed | A scene heading is typed. INT. and EXT. are recognised and set as headings |
| `get_scene_review`, `save_scene_review`, `get_project_scene_reviews`, `save_scene_review_batch`, `get_revision_overview`; RevisionsPanel, ReviewSidebar | Joined | Earlier versions of each file with a comparison, comments, and the state of each scene |
| `create_snapshot`, `list_snapshots`, `preview_snapshot`, `restore_snapshot`, `delete_snapshot`; SnapshotsPanel | Kept | Snapshots of the project's text. Pictures and sounds are not in them |
| `get_bundled_templates`, `apply_template`; TemplateBrowser | Not needed | The donor bundles none |
| `get_user_templates`, `save_project_as_template`, `delete_user_template` | Owner | A manuscript's chapters and scenes as a pattern for the next one |

## Readers and editors

| Catalyst | Mark | In the Codex |
|---|---|---|
| `create_native_review_package`, `export_editorial_review`, `editorial_sources`, `read_native_review_distributions`, `list_editorial_rounds` | Kept | Readers and editors: copies sent, and to whom |
| `import_editorial_feedback`, `get_editorial_feedback`, `decide_editorial_feedback` | Kept | What came back, each change taken or left by the writer |
| `open_editorial_package`, `open_local_editorial_review`, `save_editorial_session`, `export_editorial_feedback`, `export_editorial_recovery`, `take_editorial_open_files`; EditorialWorkspace, EditorialManuscript | Owner | A reader's own screen inside the program. A copy is now a folder of Markdown files that any editor opens |
| `reply_editorial_feedback`, `export_editorial_reply` | Owner | Answers sent back to a reader |

## In and out

| Catalyst | Mark | In the Codex |
|---|---|---|
| `preview_rpg_content_import`, `apply_rpg_content_import` | Kept | Import: Markdown, Obsidian, pictures, Foundry VTT, Roll20, Fantasy Grounds, PDF |
| `preview_import`, `import_plottr`, `import_ywriter`, `import_markdown`, `import_longform`, `import_scrivener`, `import_novelwriter`; ImportLongformDialog, ImportProgressDialog | Kept | Writing, Bring in a manuscript |
| `reimport_project`, `get_sync_preview`, `apply_sync`; SyncDialog, SyncSummaryDialog | Owner | Bringing the same outside manuscript in again and merging it. Now it is added as new chapters |
| `export_to_markdown`, `export_to_longform`, `export_to_docx`, `export_to_epub`, `export_to_scrivener`, `export_to_novelwriter`, `export_workspace_document`, `export_workspace_exchange`, `get_export_prototype_document`, `save_export_prototype_html`; ExportWorkspace, ExportDialog, ClassicExportDialog, ExportSuccessDialog | Joined | Export or print, for manuscripts and for pages |
| `preview_scrivener_matches`; ScrivenerMatchDialog | Changed | A Scrivener export is a new project. It is not written into one that exists |
| `generate_treatment` | Kept | Treatment |

## Table

| Catalyst | Mark | In the Codex |
|---|---|---|
| `load_gm_screen`, `save_gm_screen`; GmScreenWorkspace | Joined | GM Screen, with panes that read the rules from the library |
| `start_dice_session`, `append_dice_roll`, `get_dice_session_history`, `list_dice_sessions` | Joined | The Dice Tray writes to the campaign's roll logs |
| `list_soundboard_audio`, `read_soundboard_audio`, `load_soundboard_layout`, `save_soundboard_layout`, `import_soundboard_audio`; SoundboardWorkspace | Kept | Soundboard, for every campaign |

## Files and recovery

| Catalyst | Mark | In the Codex |
|---|---|---|
| `list_document_recovery_candidates`, `preview_document_recovery_candidate`, `review_document_recovery_restore`, `restore_document_recovery_candidate`; RecoveryManagerDialog | Kept | Recovery |
| `get_git_workspace_status`, `git_initialize`, `git_set_origin`, `git_commit_all`, `git_pull`, `git_push`, `git_fetch`; GitWorkspace | Owner | Belongs to Cindrix Source Control. See below |

## The program itself

| Catalyst | Mark | In the Codex |
|---|---|---|
| ModuleRail, DialogHeader, ErrorToast, Tooltip, ContextMenu, BrandWordmark | Joined | The Codex's own navigation, windows and messages |
| CommandPalette | Joined | Search, Ctrl+K |
| AboutDialog | Joined | Settings, About, with the licences |
| SettingsDialog | Joined | Settings |
| AppearanceSettings | Changed | Frost Blue, as approved. Catalyst's light theme is not carried over |
| `get_keyboard_shortcuts`, `set_keyboard_shortcuts`, `suspend_keyboard_shortcuts`; KeyboardSettings | Owner | Shortcuts are listed and can be switched off, not reassigned |
| Onboarding, GuidanceOverlay | Owner | Introduction and tips. The example campaign is there to look around in |
| `submit_feedback`; FeedbackDialog | Owner | Sent to an address on the internet. The Codex contacts nothing by itself |
| PluginSettings, `plugin.rs` | Owner | Deferred by the owner's Extensions directive of 2026-12-25 |
| `qa_capabilities`, `qa_set_viewport`, `qa_snapshot`, `create_demo_fixture` | Not needed | The donor's developer tools |

## GitHub and Cindrix Source Control

Catalyst's Git screen runs a commit of everything, pull, push and fetch for the project folder. It was reviewed against the boundary the owner set:

- The directive of 2026-12-31 says not to absorb Cindrix Source Control into the Codex. The specification of 2026-12-26 had planned a Source Control tab here, built from that program's shared parts. The later one is followed: the Codex has no Git screen.
- Nothing is lost for the files. A campaign is an ordinary folder, so Git, GitHub Desktop or Cindrix Source Control can keep its history. The Codex notices changes made by them and asks before writing over one.
- Cindrix Source Control has a specification and no program yet. Until it does, Git needs another tool.

## For the owner to decide

None of these blocks the rest. The proposal is what happens if nothing is said.

| Capability | Proposal |
|---|---|
| Git and GitHub | Leave to Cindrix Source Control |
| The book foundation questionnaire | Leave out: About this manuscript asks for the same essentials |
| Merging an outside manuscript a second time | Leave out. The Codex's files are the manuscript after the first import |
| A reader's own screen, and answers to readers | Later, if editors who do not use plain files are expected |
| Colours for tags, renaming and adding tags in bulk, saved filters | Later |
| A manuscript as a pattern for new ones | Later. Copying the project's folder does most of it |
| Reassigning keyboard shortcuts | Later |
| Introduction and tips | Later, once the screens are accepted |
| Feedback over the internet | Leave out |
| Plugins | Already deferred by the owner |
