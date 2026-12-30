import { useCallback } from 'react';

import { useAppDispatch } from '../../lib/use-app-dispatch';
import { useTabPanelId } from '../../lib/tab-panel';
import { useTabSelector } from '../../lib/use-tab-selector';
import { useFireAsync } from '../../lib/use-error-handling';
import { useSnackbar } from '../../dialogs/snackbar';
import { useBusy } from '../../dialogs/busy';
import { useShowChangesDialog } from './changes-selection-dialog';
import { BulkUpdatesData, BulkUpdatesStats, coreValidation } from '../../../store/core-designer/types';
import { 
  prepareImportFromProject, prepareImportFromOnline, applyBulkUpdates, 
  prepareDeploy, applyDeploy, validateProject, clearTemplateExport
} from '../../../store/core-designer/actions';
import { getActiveTemplateId } from '../../../store/core-designer/selectors';
import { useImportFromProjectSelectionDialog, useImportFromOnlineSelectionDialog } from './import-selection-dialog';
import { useShowValidationDialog } from './validation-dialog';
import { useShowDeployDialog } from './deploy-dialog';

export function useImportFromProject() {
  const tabId = useTabPanelId();
  const fireAsync = useFireAsync();
  const dispatch = useAppDispatch();
  const showImportFromProjectSelectionDialog = useImportFromProjectSelectionDialog();
  const executeBulkUpdate = useExecuteRefresh();

  return useCallback(() => {
    fireAsync(async () => {
      const { status, config } = await showImportFromProjectSelectionDialog();
      if (status !== 'ok') {
        return;
      }

      const bulkUpdatesData = await dispatch(prepareImportFromProject({ tabId, config }));
      await executeBulkUpdate(bulkUpdatesData);
    });
  }, [fireAsync, dispatch, showImportFromProjectSelectionDialog, executeBulkUpdate]);
}

export function useImportFromOnline() {
  const tabId = useTabPanelId();
  const fireAsync = useFireAsync();
  const dispatch = useAppDispatch();
  const showImportFromOnlineSelectionDialog = useImportFromOnlineSelectionDialog();
  const executeBulkUpdate = useExecuteRefresh();

  return useCallback(() => {
    fireAsync(async () => {
      const { status, config } = await showImportFromOnlineSelectionDialog();
      if (status !== 'ok') {
        return;
      }

      const bulkUpdatesData = await dispatch(prepareImportFromOnline({ tabId, config }));
      await executeBulkUpdate(bulkUpdatesData);
    });
  }, [fireAsync, dispatch, showImportFromOnlineSelectionDialog, executeBulkUpdate]);
}

export function useClearTemplateExport(exportType: 'config' | 'member', exportId: string) {
  const fireAsync = useFireAsync();
  const dispatch = useAppDispatch();
  const templateId = useTabSelector(getActiveTemplateId)!; // exports are only shown on a template
  const executeBulkUpdate = useExecuteRefresh();

  return useCallback(() => {
    fireAsync(async () => {
      const bulkUpdatesData = await dispatch(clearTemplateExport({ templateId, exportType, exportId }));
      await executeBulkUpdate(bulkUpdatesData);
    });
  }, [fireAsync, dispatch, executeBulkUpdate, templateId, exportType, exportId]);
}

function useExecuteRefresh() {
  const tabId = useTabPanelId();
  const dispatch = useAppDispatch();
  const showChangesDialog = useShowChangesDialog();
  const { enqueueSnackbar } = useSnackbar();

  return useCallback(async (bulkUpdatesData: BulkUpdatesData) => {
    const { changes, serverData } = bulkUpdatesData;
    if (changes.length === 0) {
      enqueueSnackbar('Le projet est déjà à jour.', { variant: 'info' });
      return;
    }

    const { status, selection } = await showChangesDialog(changes);
    if (status !== 'ok') {
      return;
    }

    const stats = await dispatch(applyBulkUpdates({ tabId, selection, serverData }));

    enqueueSnackbar(formatRefreshNotification(stats), { variant: 'success' });
  }, [dispatch, enqueueSnackbar]);
}

function formatRefreshNotification(stats: BulkUpdatesStats) {
  let pluginsText = null;
  let componentsText = null;
  let templatesText = null;
  let bindingsText = null;

  if (stats.plugins === 1) {
    pluginsText = `${stats.plugins} plugin`;
  } else if (stats.plugins > 1) {
    pluginsText = `${stats.plugins} plugins`;
  }

  if (stats.components === 1) {
    componentsText = `${stats.components} composant`;
  } else if (stats.components > 1) {
    componentsText = `${stats.components} composants`;
  }

  if (stats.templates === 1) {
    templatesText = `${stats.templates} template`;
  } else if (stats.templates > 1) {
    templatesText = `${stats.templates} templates`;
  }

  if (stats.bindings === 1) {
    bindingsText = `${stats.bindings} binding`;
  } else if (stats.bindings > 1) {
    bindingsText = `${stats.bindings} bindings`;
  }

  const list = [pluginsText, componentsText, templatesText, bindingsText].filter(item => item).join(', ');
  const total = stats.plugins + stats.components + stats.templates + stats.bindings;
  return total > 1 ? `${list} ont été mis à jour` : `${list} a été mis à jour`;
}

export function useProjectValidation() {
  const tabId = useTabPanelId();
  const dispatch = useAppDispatch();
  const fireAsync = useFireAsync();
  const showDialog = useShowValidationDialog();
  const { enqueueSnackbar } = useSnackbar();

  return useCallback(() => {
    fireAsync(async () => {
      const errors = await dispatch(validateProject({ tabId }));
      if (errors.length === 0) {
        enqueueSnackbar('Le projet a été validé sans erreur.', { variant: 'success' });
      } else {
        await showDialog(errors);
      }
    });
  }, [tabId, dispatch, fireAsync, showDialog, enqueueSnackbar]);
}

export function useProjectDeploy() {
  const tabId = useTabPanelId();
  const dispatch = useAppDispatch();
  const fireAsync = useFireAsync();
  const validate = useValidate();
  const showDeployDialog = useShowDeployDialog();
  const { enqueueSnackbar } = useSnackbar();
  const wrapBusy = useBusy('Déploiement en cours ...');

  return useCallback(() => {
    fireAsync(async () => {
      const { validation, changes, serverData } = await dispatch(prepareDeploy({ tabId }));
      if (!await validate(validation)) {
        return;
      }

      if (changes.bindings.length === 0 && changes.components.length === 0) {
        enqueueSnackbar('Le déploiement du projet est déjà à jour, rien à déployer.', { variant: 'info' });
        return;  
      }

      const { status } = await showDeployDialog(changes);
      if (status === 'cancel') {
        return;
      }
      
      await wrapBusy(async () => {
        await dispatch(applyDeploy({ tabId, serverData }));
      });

      enqueueSnackbar('Le projet a été deployé avec succès.', { variant: 'success' });
    });
  }, [fireAsync, dispatch]);
}

function useValidate() {
  const showValidationDialog = useShowValidationDialog({ isConfirm: true });

  return useCallback(async (validation: coreValidation.Item[]) => {
    if (validation.length === 0) {
      return true;
    }

    const { status } = await showValidationDialog(validation);
    return status === 'ok';
  }, [showValidationDialog]);
}