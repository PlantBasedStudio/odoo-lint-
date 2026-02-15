from odoo import models, fields, api


class BadModel(models.Model):
    _name = 'Test.BadModel'

    name = fields.Char()

    def bad_method(self, user_input):
        self.env.cr.execute(f"SELECT * FROM res_users WHERE login = '{user_input}'")

    def also_bad(self):
        self.sudo().write({'active': False})
