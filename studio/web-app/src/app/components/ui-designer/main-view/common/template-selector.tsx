import { FunctionComponent } from 'react';
import { useSelector } from 'react-redux';
import Autocomplete from '@mui/material/Autocomplete';
import TextField from '@mui/material/TextField';

import { useTabSelector } from '../../../lib/use-tab-selector';
import { getTemplatesIds, getTemplatesMap } from '../../../../store/ui-designer/selectors';

export interface TemplateSelectorProps {
  nullable?: boolean;
  value: string;
  onChange: (value: string) => void;
}

const TemplateSelector: FunctionComponent<TemplateSelectorProps> = ({ nullable = false, value, onChange }) => {
  const templatesIds = useTabSelector(getTemplatesIds);
  const templatesMap = useSelector(getTemplatesMap);

  return (
    <Autocomplete
      disableClearable={!nullable}
      options={templatesIds}
      getOptionLabel={id => templatesMap[id]?.templateId || ''}
      sx={{ flex: 1 }}
      renderInput={(params) => <TextField {...params} variant="outlined" />}
      value={value}
      onChange={(event, newValue) => {
        if (newValue) {
          onChange(newValue);
        }
      }}
    />
  );
};

export default TemplateSelector;
