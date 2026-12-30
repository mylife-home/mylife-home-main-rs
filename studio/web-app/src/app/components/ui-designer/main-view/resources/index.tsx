import { FunctionComponent, useState, useMemo, useEffect } from 'react';
import { useSelector } from 'react-redux';
import Tooltip from '@mui/material/Tooltip';
import IconButton from '@mui/material/IconButton';
import ListItem from '@mui/material/ListItem';
import ListItemButton from '@mui/material/ListItemButton';
import ListItemText from '@mui/material/ListItemText';
import ListItemIcon from '@mui/material/ListItemIcon';
import Divider from '@mui/material/Divider';
import CloudUploadIcon from '@mui/icons-material/CloudUpload';
import CloudDownloadIcon from '@mui/icons-material/CloudDownload';
import EditIcon from '@mui/icons-material/Edit';
import DeleteIcon from '@mui/icons-material/Delete';

import { useAppDispatch } from '../../../lib/use-app-dispatch';
import DeleteButton from '../../../lib/delete-button';
import UploadButton from '../../../lib/upload-button';
import { Container, Title } from '../../../lib/main-view-layout';
import { ResourceIcon } from '../../../lib/icons';
import { useTabSelector } from '../../../lib/use-tab-selector';
import { useRenameDialog } from '../../../dialogs/rename';
import { useFireAsync } from '../../../lib/use-error-handling';
import { useTabPanelId } from '../../../lib/tab-panel';
import { makeUniqueId } from '../../../lib/make-unique-id';
import { AppState } from '../../../../store/types';
import { getResourcesIds, getResource, getResourcesMap, makeGetResourceUsage } from '../../../../store/ui-designer/selectors';
import { setResource, clearResource, renameResource } from '../../../../store/ui-designer/actions';
import { UiResource } from '../../../../store/ui-designer/types';
import { useRemoveUsageConfirmDialog } from '../common/remove-usage-confirm-dialog';
import { ItemList, UploadRoot } from '../common/list-detail-layout';
import Display from './display';
import { formatBinaryLength, download } from './utils';

const Resources: FunctionComponent = () => {
  const fireAsync = useFireAsync();
  const resourcesIds = useTabSelector(getResourcesIds);
  const resourcesMap = useSelector(getResourcesMap);
  const resourcesNames = useMemo(() => resourcesIds.map(id => resourcesMap[id].resourceId), [resourcesIds, resourcesMap]);
  const { setResource } = useResourcesActions();
  const [selection, select] = useSelection();
  
  const onUploadFiles = (uploadFiles: File[]) =>
    fireAsync(async () => {
      // this does not really support concurrency
      const existingNames = new Set(resourcesNames);
      for (const file of uploadFiles) {
        // ignore non-image files
        if (!file.type.startsWith('image/')) {
          continue;
        }

        const resource = await fileToResource(file);
        resource.resourceId = makeUniqueId(existingNames, resource.resourceId);
        existingNames.add(resource.resourceId);
        setResource(resource);
      }
    });

  return (
    <Container
      title={
        <>
          <Title text="Resources" icon={ResourceIcon} />
  
          <Tooltip title="Ajouter des ressources (ou drag'n'drop)">
            <UploadButton sx={{ color: 'success.main' }} accept="image/*" multiple onUploadFiles={onUploadFiles}>
              <CloudUploadIcon />
            </UploadButton>
          </Tooltip>
        </>
      }
    >
      <UploadRoot accept="image/*" multiple onUploadFiles={onUploadFiles}>
        <ItemList disablePadding>
          {resourcesIds.map((id) => (
            <ResourceItem key={id} id={id} selected={selection === id} onSelect={() => select(id)} />
          ))}
        </ItemList>

        <Divider orientation="vertical" />
        
        {selection && (
          <Display id={selection} />
        )}
      </UploadRoot>
    </Container>
  );
};

export default Resources;

const ResourceItem: FunctionComponent<{ id: string; selected: boolean; onSelect: () => void; }> = ({ id, selected, onSelect }) => {
  const getResourceUsage = useMemo(() => makeGetResourceUsage(), []);
  const resources = useTabSelector(getResourcesIds);
  const resource = useSelector((state: AppState) => getResource(state, id));
  const usage = useTabSelector((state, tabId) => getResourceUsage(state, tabId, id));
  const { setResource, renameResource, clearResource } = useResourcesActions();
  const fireAsync = useFireAsync();
  const showRenameDialog = useRenameDialog(resources, resource.resourceId, 'Entrer le nouveau nom de ressource');
  const showRemoveUsageConfirmDialog = useRemoveUsageConfirmDialog();

  const onRename = () =>
    fireAsync(async () => {
      const { status, newName } = await showRenameDialog();
      if (status === 'ok') {
        renameResource(resource.id, newName);
      }
    });

  const onReplace = (uploadFiles: File[]) =>
    fireAsync(async () => {
      const file = uploadFiles[0];

      // ignore non-image files
      if (!file.type.startsWith('image/')) {
        return;
      }

      const newResource = await fileToResource(file);
      newResource.resourceId = resource.resourceId; // keep old name, as we replace
      setResource(newResource);
    });
    
  const onRemoveWithUsage = () =>
    fireAsync(async () => {
      const { status } = await showRemoveUsageConfirmDialog({ 
        title: 'Supprimer la ressource',
        message: 'La ressource est utilisée :',
        usage
      });
      
      if (status === 'ok') {
        clearResource(resource.id);
      }
    });

  const onRemove = () => {
    clearResource(resource.id);
  };

  return (
    <ListItem
      disablePadding
      secondaryAction={
        <>
          <Tooltip title="Renommer">
            <IconButton onClick={onRename}>
              <EditIcon />
            </IconButton>
          </Tooltip>

          <Tooltip title="Télécharger">
            <IconButton onClick={() => download(resource)}>
              <CloudDownloadIcon />
            </IconButton>
          </Tooltip>

          <Tooltip title="Remplacer">
            <UploadButton sx={{ color: 'success.main' }} accept="image/*" onUploadFiles={onReplace}>
              <CloudUploadIcon />
            </UploadButton>
          </Tooltip>

          {usage.length === 0 ? (
            <DeleteButton icon tooltip="Supprimer" onConfirmed={onRemove} />
          ) : (
            <Tooltip title="Supprimer">
              <IconButton sx={{ color: 'error.main' }} onClick={onRemoveWithUsage}>
                <DeleteIcon />
              </IconButton>
            </Tooltip>
          )}
        </>
      }
    >
      <ListItemButton selected={selected} onClick={onSelect}>
        <ListItemIcon>
          <ResourceIcon />
        </ListItemIcon>

        <ListItemText primary={resource.resourceId} secondary={`${resource.mime} - ${formatBinaryLength(resource)}`} />
      </ListItemButton>
    </ListItem>
  );
};

function useResourcesActions() {
  const tabId = useTabPanelId();
  const dispatch = useAppDispatch();

  return useMemo(() => ({
    setResource: (resource: NewResource) => dispatch(setResource({ tabId, resource })),
    clearResource: (resourceId: string) => dispatch(clearResource({ resourceId })),
    renameResource: (resourceId: string, newId: string) => dispatch(renameResource({ resourceId, newId })),
  }), [dispatch, tabId]);
}

type NewResource = Omit<UiResource, 'id'>;

async function fileToResource(file: File): Promise<NewResource> {
  const buffer = await file.arrayBuffer();
  const binaryString = new Uint8Array(buffer).reduce((data, byte) => data + String.fromCharCode(byte), '');
  const data = btoa(binaryString);

  const filename = file.name;
  const resourceId = filename.substring(0, filename.lastIndexOf('.')) || filename;

  return { resourceId, mime: file.type, data };
}

function useSelection(): [string | null, (id: string) => void] {
  const ids = useTabSelector(getResourcesIds);
  const [selection, select] = useState<string | null>(null);
  const idSet = useMemo(() => new Set(ids), [ids]);

  // auto-reset selection to null if id does not exist anymore (deleted/renamed)
  useEffect(() => {
    if (selection && !idSet.has(selection)) {
      select(null);
    }
  }, [selection, idSet]);

  const finalSelection = selection && idSet.has(selection) ? selection : null;

  return [finalSelection, select];
}
