import { FunctionComponent } from 'react';
import { useSelector } from 'react-redux';
import Autocomplete from '@mui/material/Autocomplete';
import TextField from '@mui/material/TextField';

import { useTabSelector } from '../../../lib/use-tab-selector';
import { getWindowsIds, getWindowsMap } from '../../../../store/ui-designer/selectors';

export interface WindowSelectorProps {
  nullable?: boolean;
  value: string | null;
  onChange: (value: string | null) => void;
}

const WindowSelector: FunctionComponent<WindowSelectorProps> = ({ nullable = false, value, onChange }) => {
  const windowsIds = useTabSelector(getWindowsIds);
  const windowsMap = useSelector(getWindowsMap);

  return (
    <Autocomplete
      disableClearable={!nullable}
      options={windowsIds}
      getOptionLabel={id => windowsMap[id]?.windowId || ''}
      sx={{ flex: 1 }}
      renderInput={(params) => <TextField {...params} variant="outlined" />}
      value={value}
      onChange={(event, newValue) => {
        onChange(newValue);
      }}
    />
  );
};

export default WindowSelector;
