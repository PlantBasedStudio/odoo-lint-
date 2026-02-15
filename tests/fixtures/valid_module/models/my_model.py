from odoo import models, fields, api


class MyModel(models.Model):
    _name = 'test.my.model'
    _description = 'Test Model'

    name = fields.Char(string='Name', required=True)
    value = fields.Integer(string='Value')
    active = fields.Boolean(default=True)

    def compute_something(self):
        """Safe method with proper SQL usage."""
        self.env.cr.execute("SELECT id FROM test_my_model WHERE active = %s", (True,))
