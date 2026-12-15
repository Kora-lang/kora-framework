'use strict';

const fs = require('fs');
const path = require('path');

/**
 * Canonical Kora file & language icon mappings.
 * Maps Kora-owned extensions and filenames to SVG basenames inside `icons/`.
 * Never touches non-Kora file types so it has zero conflict with Material Icon Theme
 * or any other installed File Icon Theme.
 */
const KORA_FILE_ICON_MAP = Object.freeze({
    '*.kora': 'kora-file',
    '*.kr': 'kora-file',
    '*.controller.kora': 'kora-controller',
    '*.controller.kr': 'kora-controller',
    '*.router.kora': 'kora-routes',
    '*.router.kr': 'kora-routes',
    '*.routes.kora': 'kora-routes',
    '*.routes.kr': 'kora-routes',
    '*.service.kora': 'kora-service',
    '*.service.kr': 'kora-service',
    '*.repository.kora': 'kora-repository',
    '*.repository.kr': 'kora-repository',
    '*.repo.kora': 'kora-repository',
    '*.repo.kr': 'kora-repository',
    '*.entity.kora': 'kora-entity',
    '*.entity.kr': 'kora-entity',
    '*.dto.kora': 'kora-dto',
    '*.dto.kr': 'kora-dto',
    '*.model.kora': 'kora-model',
    '*.model.kr': 'kora-model',
    '*.models.kora': 'kora-model',
    '*.models.kr': 'kora-model',
    '*.interface.kora': 'kora-interface',
    '*.interface.kr': 'kora-interface',
    '*.enum.kora': 'kora-enum',
    '*.enum.kr': 'kora-enum',
    '*.middleware.kora': 'kora-middleware',
    '*.middleware.kr': 'kora-middleware',
    '*.guard.kora': 'kora-middleware',
    '*.guard.kr': 'kora-middleware',
    '*.validator.kora': 'kora-validator',
    '*.validator.kr': 'kora-validator',
    '*.event.kora': 'kora-event',
    '*.event.kr': 'kora-event',
    '*.events.kora': 'kora-event',
    '*.events.kr': 'kora-event',
    '*.seeder.kora': 'kora-seeder',
    '*.seeder.kr': 'kora-seeder',
    '*.seeders.kora': 'kora-seeder',
    '*.seeders.kr': 'kora-seeder',
    '*.seed.kora': 'kora-seeder',
    '*.seed.kr': 'kora-seeder',
    '*.test.kora': 'kora-test',
    '*.test.kr': 'kora-test',
    '*.spec.kora': 'kora-test',
    '*.spec.kr': 'kora-test',
    '*.module.kora': 'kora-module',
    '*.module.kr': 'kora-module',
    '*.view.kora': 'kora-view',
    '*.view.kr': 'kora-view',
    '*.view.html': 'kora-view',
    '*.page.kora': 'kora-page',
    '*.page.kr': 'kora-page',
    '*.page.html': 'kora-page',
    '*.component.kora': 'kora-component',
    '*.component.kr': 'kora-component',
    '*.component.html': 'kora-component',
    '*.ui.kora': 'kora-component',
    '*.ui.kr': 'kora-component',
    '*.ui.html': 'kora-component',
    '*.layout.kora': 'kora-layout',
    '*.layout.kr': 'kora-layout',
    '*.layout.html': 'kora-layout',
    'kora.toml': 'kora-config',
    'kora.lock': 'kora-config'
});

const KORA_LANGUAGE_ICON_MAP = Object.freeze({
    kora: 'kora-file'
});

const BARE_BROKEN_KORA_ICON_NAMES = new Set([
    'kora',
    ...Object.values(KORA_FILE_ICON_MAP)
]);

/**
 * Checks whether an existing Material Icon Theme association value was written by Kora
 * (possibly an older Kora extension version) or is a broken bare Kora icon name that
 * does not exist inside Material Icon Theme's bundled icons directory.
 */
function isManagedOrBrokenKoraIconValue(value, materialIconsDir) {
    if (typeof value !== 'string' || value.trim().length === 0) {
        return true;
    }
    const normalized = value.trim().replace(/\\/g, '/').toLowerCase();

    // Older or current Kora extension relative path
    if (/^\.\.\/\.\.\/kora-(?:framework|lang)\.kora-vscode-[^/]+\/icons\/kora-[a-z-]+$/i.test(normalized)) {
        return true;
    }

    // Legacy bare icon names (e.g. "kora", "kora-controller") that do NOT exist in Material Icon Theme
    if (BARE_BROKEN_KORA_ICON_NAMES.has(normalized)) {
        if (!materialIconsDir) return true;
        return !fs.existsSync(path.join(materialIconsDir, `${normalized}.svg`));
    }

    return false;
}

/**
 * Computes the POSIX relative prefix from Material Icon Theme's `icons/` directory
 * to Kora's `icons/` directory, and verifies that Material Icon Theme's `.toLowerCase()`
 * normalization still resolves to real SVG files on disk.
 */
function computeMaterialRelativeIconsPrefix(materialExtPath, koraExtPath) {
    if (!materialExtPath || !koraExtPath) {
        return null;
    }

    const materialIconsDir = path.join(materialExtPath, 'icons');
    const koraIconsDir = path.join(koraExtPath, 'icons');
    if (!fs.existsSync(koraIconsDir)) {
        return null;
    }

    const rel = path.relative(materialIconsDir, koraIconsDir).split(path.sep).join('/');
    // Material Icon Theme's official custom icon resolution expects icons inside the
    // shared VS Code extensions root (two levels up from `<material>/icons/`).
    if (!rel.startsWith('../../') || rel.startsWith('../../../')) {
        return null;
    }

    // Material Icon Theme lowercases association values when writing material-icons.json.
    // Verify the lowercased path actually resolves on case-sensitive filesystems (Linux).
    const lowerRel = rel.toLowerCase();
    const probePath = path.resolve(materialIconsDir, lowerRel, 'kora-file.svg');
    if (!fs.existsSync(probePath)) {
        return null;
    }

    return lowerRel;
}

/**
 * Merges Kora's file/language associations into an existing association map without
 * overwriting any non-Kora keys or custom non-Kora user overrides.
 */
function mergeKoraAssociations(existingMap, targetMap, relativePrefix, koraIconsDir, materialIconsDir) {
    const merged = Object.assign({}, existingMap && typeof existingMap === 'object' ? existingMap : {});
    let changed = false;

    for (const [pattern, iconName] of Object.entries(targetMap)) {
        const svgPath = path.join(koraIconsDir, `${iconName}.svg`);
        if (!fs.existsSync(svgPath)) {
            continue;
        }

        const desiredValue = `${relativePrefix}/${iconName}`;
        const currentValue = merged[pattern];

        if (currentValue === desiredValue) {
            continue;
        }

        if (currentValue === undefined || isManagedOrBrokenKoraIconValue(currentValue, materialIconsDir)) {
            merged[pattern] = desiredValue;
            changed = true;
        }
    }

    return { merged, changed };
}

/**
 * Synchronizes Kora's custom SVG file icons with `PKief.material-icon-theme` via its
 * documented `material-icon-theme.files.associations` and `languages.associations`
 * User Settings, without ever changing `workbench.iconTheme` or affecting other icons.
 */
async function syncKoraIconsWithMaterialTheme(vscode, context, options = {}) {
    const { forceNotify = false } = options;

    try {
        const koraCfg = vscode.workspace.getConfiguration('kora');
        const autoSyncEnabled = koraCfg.get('icons.syncWithMaterialIconTheme', true);
        if (!autoSyncEnabled && !forceNotify) {
            return { synced: false, reason: 'disabled' };
        }

        const materialExt = vscode.extensions.getExtension('PKief.material-icon-theme');
        if (!materialExt) {
            if (forceNotify) {
                vscode.window.showInformationMessage(
                    'Material Icon Theme is not installed. Kora uses its built-in language icon or you can run "Kora: Activate Kora File Icons Theme".'
                );
            }
            return { synced: false, reason: 'material-not-installed' };
        }

        const relativePrefix = computeMaterialRelativeIconsPrefix(materialExt.extensionPath, context.extensionPath);
        if (!relativePrefix) {
            if (forceNotify) {
                vscode.window.showWarningMessage(
                    'Could not resolve shared extensions path between Kora and Material Icon Theme. Ensure both extensions are installed in the same IDE extensions folder.'
                );
            }
            return { synced: false, reason: 'path-unresolved' };
        }

        const koraIconsDir = path.join(context.extensionPath, 'icons');
        const materialIconsDir = path.join(materialExt.extensionPath, 'icons');
        const materialCfg = vscode.workspace.getConfiguration('material-icon-theme');

        const filesInspect = materialCfg.inspect('files.associations');
        const currentGlobalFiles = (filesInspect && filesInspect.globalValue) || {};
        const filesMerge = mergeKoraAssociations(
            currentGlobalFiles,
            KORA_FILE_ICON_MAP,
            relativePrefix,
            koraIconsDir,
            materialIconsDir
        );

        const langsInspect = materialCfg.inspect('languages.associations');
        const currentGlobalLangs = (langsInspect && langsInspect.globalValue) || {};
        const langsMerge = mergeKoraAssociations(
            currentGlobalLangs,
            KORA_LANGUAGE_ICON_MAP,
            relativePrefix,
            koraIconsDir,
            materialIconsDir
        );

        if (filesMerge.changed) {
            await materialCfg.update('files.associations', filesMerge.merged, vscode.ConfigurationTarget.Global);
        }
        if (langsMerge.changed) {
            await materialCfg.update('languages.associations', langsMerge.merged, vscode.ConfigurationTarget.Global);
        }

        const updated = filesMerge.changed || langsMerge.changed;
        if (forceNotify) {
            vscode.window.showInformationMessage(
                updated
                    ? 'Kora file icons synced cleanly with Material Icon Theme (zero conflicts with other icons).'
                    : 'Kora file icons are already up to date in Material Icon Theme.'
            );
        }

        return { synced: true, updated, relativePrefix };
    } catch (err) {
        if (forceNotify) {
            vscode.window.showErrorMessage(`Failed to sync Kora icons with Material Icon Theme: ${err.message}`);
        }
        return { synced: false, reason: 'error', error: err.message };
    }
}

module.exports = {
    KORA_FILE_ICON_MAP,
    KORA_LANGUAGE_ICON_MAP,
    isManagedOrBrokenKoraIconValue,
    computeMaterialRelativeIconsPrefix,
    mergeKoraAssociations,
    syncKoraIconsWithMaterialTheme
};
