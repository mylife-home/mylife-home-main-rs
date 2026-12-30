import { FunctionComponent } from 'react';
import { useSelector } from 'react-redux';
import { styled, CSSObject, Theme } from '@mui/material/styles';
import Autocomplete, { AutocompleteRenderInputParams } from '@mui/material/Autocomplete';
import TextField from '@mui/material/TextField';
import InputAdornment from '@mui/material/InputAdornment';

import { useTabSelector } from '../../../lib/use-tab-selector';
import { AppState } from '../../../../store/types';
import { getResourcesIds, getResourcesMap, getResource } from '../../../../store/ui-designer/selectors';
import Image from './image';

const iconStyle = ({ theme }: { theme: Theme }): CSSObject => ({
  width: 16,
  height: 16,
  marginRight: theme.spacing(1),
});

const ResourceIcon = styled(Image)(iconStyle);
const EmptyIcon = styled('div')(iconStyle);

export interface ResourceSelectorProps {
  nullable?: boolean;
  value: string;
  onChange: (value: string) => void;
}

const ResourceSelector: FunctionComponent<ResourceSelectorProps> = ({ nullable = false, value, onChange }) => {
  const resourcesIds = useTabSelector(getResourcesIds);
  const resourcesMap = useSelector(getResourcesMap);

  return (
    <Autocomplete
      disableClearable={!nullable}
      options={resourcesIds}
      sx={{ flex: 1 }}
      getOptionLabel={id => resourcesMap[id]?.resourceId || ''}
      renderOption={({ key, ...props }, option) => <li key={key} {...props}><OptionRenderer id={option} /></li>}
      renderInput={(params) => <InputRenderer params={params} value={value} label={resourcesMap[value]?.resourceId} />}
      value={value}
      onChange={(event: any, newValue: string) => {
        onChange(newValue);
      }}
    />
  );
};

export default ResourceSelector;

const InputRenderer: FunctionComponent<{ params: AutocompleteRenderInputParams; value: string; label: string }> = ({ params, value, label }) => {
  const editorValue = (params.slotProps.htmlInput as { value: string })?.value;
  const showImage = label && editorValue === label; // do not show image while editing

  const startAdornment = (
    <InputAdornment position="start">{showImage ? <ResourceIcon resource={value} /> : <EmptyIcon />}</InputAdornment>
  );

  return <TextField {...params} variant="outlined" slotProps={{ ...params.slotProps, input: { ...params.slotProps.input, startAdornment } }} />;
};

const OptionRenderer: FunctionComponent<{ id: string }> = ({ id }) => {
  const resource = useSelector((state: AppState) => getResource(state, id));

  return (
    <>
      <ResourceIcon resource={id} />
      {resource.resourceId}
    </>
  );
};
