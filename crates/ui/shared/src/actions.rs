/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/17 17:55:47.335117
+ Revised: 	2026/12/02 16:35:30.215823
*/

//! Every command the window binds to a key or a menu, shared so each part of the window handles
//! the same actions.

use gpui::actions;

actions!(
    orin,
    [
        Quit,
        OpenProject,
        RefreshProject,
        ToggleTerminal,
        ToggleAgents,
        ToggleReview,
        ToggleWideReview,
        ShowChanges,
        SplitEditorRight,
        NextTab,
        PreviousTab,
        CloseTab,
        ShowFiles,
        NewAgent,
        NewChat,
        NextAgentNeedingYou,
        ShowAllAgents,
        ReopenClosedSession,
        FocusComposer,
        FocusLastMessage,
        ToggleFocusView,
        SelectAgent1,
        SelectAgent2,
        SelectAgent3,
        SelectAgent4,
        SelectAgent5,
        SelectAgent6,
        SelectAgent7,
        SelectAgent8,
        SelectAgent9,
        LargerText,
        SmallerText,
        DefaultTextSize,
        OpenSettings,
        CloseSettings,
        CloseMenu,
        ShowWelcome,
        ResetLayout,
        ToggleMarkdownPreview,
        MentionInAgent,
    ]
);
