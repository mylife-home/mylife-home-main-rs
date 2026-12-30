import { FunctionComponent, useMemo } from 'react';

import { makeGetTemplateUsage } from '../../../../../store/ui-designer/selectors';
import { useTabSelector } from '../../../../lib/use-tab-selector';
import { Group, Item } from '../../../../lib/properties-layout';
import SnappedIntegerEditor from '../../common/snapped-integer-editor';
import ReadonlyStringEditor from '../../common/readonly-string-editor';
import ElementPathBreadcrumbs from '../../common/element-path-breadcrumbs';
import { useTemplateState } from '../view-state';
import { useSnapValue } from '../snap';
import TemplateExports from './template-exports';

const PropertiesTemplate: FunctionComponent = () => {
  const { template, update } = useTemplateState();
  const snap = useSnapValue();
  const usage = useTemplateUsage(template.id);

  return (
    <>
      <Group title={'Template'}>
        <Item title={'Identifiant'}>
          <ReadonlyStringEditor value={template.templateId} />
        </Item>
        <Item title={'Largeur'}>
          <SnappedIntegerEditor snap={snap} value={template.width} onChange={(value) => update({ width: value })} />
        </Item>
        <Item title={'Hauteur'}>
          <SnappedIntegerEditor snap={snap} value={template.height} onChange={(value) => update({ height: value })} />
        </Item>
      </Group>

      <TemplateExports />

      <Group title={'Utilisation'}>
        {usage.map((item, index) => (
          <Item key={index}>
            <ElementPathBreadcrumbs sx={{ flex: 1, m: 1 }} item={item} />
          </Item>
        ))}
      </Group>
    </>
  );
};

export default PropertiesTemplate;

function useTemplateUsage(id: string) {
  const getTemplateUsage = useMemo(() => makeGetTemplateUsage(), []);
  return useTabSelector((state, tabId) => getTemplateUsage(state, tabId, id));
}
